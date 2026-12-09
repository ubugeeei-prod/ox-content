use crate::parser::fast_trim::FastTrim;
use ox_content_ast::{Node, Span};

use super::Parser;
use memchr::memrchr2;

use super::line_scan::{line_end, line_terminator_end, next_line_start};
use super::pair_scan::find_triple;
use crate::error::{ParseError, ParseResult};
#[allow(unused_imports)]
use crate::{profile_span, profile_span_detail};

impl<'a> Parser<'a> {
    /// Finds the body end and cursor position after a closing fence.
    ///
    /// This helper is used only by the zero-copy fenced-code path where the
    /// opening fence has no indentation. In that case body lines do not need
    /// stripping, so the parser can search line starts in the original source
    /// and return a borrowed body slice. The tuple separates the end of code
    /// content from the end of the closing fence line.
    pub(super) fn find_fenced_close(
        &self,
        fence_char: char,
        fence_len: usize,
        body_start: usize,
    ) -> (usize, usize) {
        profile_span_detail!("parser::fenced_close_scan");
        let bytes = self.source.as_bytes();
        let fence_byte = fence_char as u8;
        let mut line_start = body_start;

        while line_start < bytes.len() {
            // A closing fence holds at least three fence bytes in a row, so
            // every line before the next such run is body: jump to the line
            // that holds it instead of testing each one.
            let Some(run) = find_triple(&bytes[line_start..], fence_byte) else {
                break;
            };
            let run = line_start + run;
            line_start = memrchr2(b'\n', b'\r', &bytes[line_start..run])
                .map_or(line_start, |offset| line_start + offset + 1);

            // Skip up to 3 leading spaces.
            let mut cursor = line_start;
            let max_indent_end = (line_start + 3).min(bytes.len());
            while cursor < max_indent_end && bytes[cursor] == b' ' {
                cursor += 1;
            }

            // Count the run of `fence_char`.
            let fence_start = cursor;
            while cursor < bytes.len() && bytes[cursor] == fence_byte {
                cursor += 1;
            }
            let count = cursor - fence_start;

            if count >= fence_len {
                // A closing fence carries nothing but trailing whitespace
                // (``` aaa is content, not a closer).
                let line_end = line_end(bytes, cursor);
                let only_ws =
                    bytes[cursor..line_end].iter().all(|byte| matches!(byte, b' ' | b'\t' | b'\r'));
                if only_ws {
                    // Body ends at `line_start`; the fence line ends at
                    // the next newline (inclusive) or EOF.
                    let after_fence = line_terminator_end(bytes, line_end);
                    return (line_start, after_fence);
                }
            }

            // Not a closing fence — move to the next line.
            line_start = next_line_start(bytes, line_start);
        }

        // No closing fence; consume everything as body.
        (bytes.len(), bytes.len())
    }

    /// Parses a fenced code block.
    pub(super) fn parse_fenced_code(
        &mut self,
        start: usize,
        opening_indent: usize,
    ) -> ParseResult<Option<Node<'a>>> {
        profile_span!("parser::parse_fenced_code");
        let bytes = self.source.as_bytes();
        // Block dispatch already measured an indent below four columns. It
        // contains only spaces, so that count is also the byte offset.
        self.position = start + opening_indent;

        let Some(&fence_byte) = bytes.get(self.position) else {
            return Err(ParseError::UnexpectedEof { span: Span::new(start as u32, start as u32) });
        };
        let fence_char = fence_byte as char;
        let mut fence_len = 0;

        while bytes.get(self.position) == Some(&fence_byte) {
            fence_len += 1;
            self.position += 1;
        }

        // Parse info string (language)
        self.skip_whitespace();
        let info_start = self.position;
        let info_end = line_end(bytes, info_start);
        let info = self.source[info_start..info_end].trim_ws();
        let (lang, meta) = if info.is_empty() {
            (None, None)
        } else if let Some(space_idx) = info.find(' ') {
            (Some(&info[..space_idx]), Some(&info[space_idx + 1..]))
        } else {
            (Some(info), None)
        };
        // Backslash escapes and entity references apply in info strings.
        let lang = lang.map(|lang| self.unescape_link_component(lang));

        self.position = line_terminator_end(bytes, info_end);

        // Fast path: when the opening fence has no indentation, the body
        // lines need no indent stripping — we can find the closing fence
        // by scanning the source and emit a zero-copy `&str` slice. This
        // is the overwhelmingly common case (almost no code block in the
        // wild is indented), and it removes both the per-line copy into a
        // growing `String` *and* the trailing `alloc_str` (which used to
        // double-allocate every code block's body).
        let body_start = self.position;
        let span;
        let value: &'a str = if opening_indent == 0 {
            let (body_end, fence_line_end) =
                self.find_fenced_close(fence_char, fence_len, body_start);
            self.position = fence_line_end;
            span = Span::new(start as u32, self.position as u32);
            let body = &self.source[body_start..body_end];
            if memchr::memchr(b'\r', body.as_bytes()).is_some() {
                self.normalize_code_block_line_endings(body)
            } else {
                body
            }
        } else {
            // Indented opening fence: lines may need leading-space stripping,
            // so a borrowed source slice would be wrong. Materialize only this
            // uncommon case, and write directly into a bump-allocated string
            // so the final AST can borrow it without a second arena copy.
            //
            // The string is sized by a first pass that finds the closing
            // fence and adds up the stripped lines. Reserving a guess instead
            // — up to 8 KiB of whatever source was left — charged every
            // indented fence that much arena however little it held:
            // 4,800 two-byte blocks in a 67 KB document took 38 MB.
            let mut value_len = 0;
            let mut body_end = body_start;

            loop {
                if self.is_at_end() {
                    break;
                }

                let line_start = self.position;
                let line = self.line_at(line_start);
                let line_indent = Self::indentation_columns(line);

                if line_indent <= 3 {
                    self.position = line_start;
                    // `line_indent` was just computed from the same leading
                    // whitespace `calc_indentation(line_start)` would re-scan,
                    // and is already <= 3, so the `.min(3)` was a no-op.
                    let indent_to_skip = line_indent;
                    for _ in 0..indent_to_skip {
                        if self.peek() == Some(' ') {
                            self.advance();
                        }
                    }

                    // Check for closing fence
                    let mut closing_fence_len = 0;
                    while self.peek() == Some(fence_char) {
                        closing_fence_len += 1;
                        self.advance();
                    }

                    if closing_fence_len >= fence_len {
                        // Skip rest of line
                        while let Some(ch) = self.peek() {
                            if matches!(ch, '\n' | '\r') {
                                self.position = next_line_start(bytes, self.position);
                                break;
                            }
                            self.advance();
                        }
                        break;
                    }
                }

                // Not a closing fence: the line is body. Count what it will
                // contribute and move on.
                let line_end = line_start + line.len();
                let stripped = Self::strip_indent_columns(line, opening_indent);
                value_len += stripped.len() + usize::from(line_end < bytes.len());
                body_end = line_terminator_end(bytes, line_end);
                self.position = body_end;
            }

            span = Span::new(start as u32, self.position as u32);
            self.indented_fence_value(body_start, body_end, opening_indent, value_len)
        };

        Ok(Some(Node::CodeBlock(self.allocator.boxed(ox_content_ast::CodeBlock {
            lang,
            meta,
            value,
            span,
        }))))
    }

    /// Builds the body of a fence whose opener was indented: the lines in
    /// `body_start..body_end`, each without up to `opening_indent` columns of
    /// leading whitespace and with its line ending written as `\n`.
    ///
    /// `value_len` is the length the caller measured for exactly this text,
    /// so the string is allocated once and never grows.
    fn indented_fence_value(
        &self,
        body_start: usize,
        body_end: usize,
        opening_indent: usize,
        value_len: usize,
    ) -> &'a str {
        let bytes = self.source.as_bytes();
        let mut value =
            ox_content_allocator::String::with_capacity_in(value_len, self.allocator.bump());
        let mut line_start = body_start;
        while line_start < body_end {
            let line = self.line_at(line_start);
            let line_end = line_start + line.len();
            value.push_str(Self::strip_indent_columns(line, opening_indent));
            if line_end < bytes.len() {
                value.push('\n');
            }
            line_start = line_terminator_end(bytes, line_end);
        }
        value.into_bump_str()
    }

    fn normalize_code_block_line_endings(&self, source: &str) -> &'a str {
        let mut value =
            ox_content_allocator::String::with_capacity_in(source.len(), self.allocator.bump());
        let bytes = source.as_bytes();
        let mut chunk_start = 0;
        let mut cursor = 0;

        while cursor < bytes.len() {
            if bytes[cursor] != b'\r' {
                cursor += 1;
                continue;
            }

            value.push_str(&source[chunk_start..cursor]);
            value.push('\n');
            cursor += if bytes.get(cursor + 1) == Some(&b'\n') { 2 } else { 1 };
            chunk_start = cursor;
        }

        value.push_str(&source[chunk_start..]);
        value.into_bump_str()
    }
}
