//! Link reference definitions (CommonMark).
//!
//! Definitions (`[label]: destination "title"`) are usable anywhere in the
//! document, including before their definition site, so the root parser
//! runs a collection pre-pass over the source before block parsing starts.
//! The pre-pass tracks just enough block structure to avoid false
//! positives — fenced code regions, indented code lines, and block quote
//! markers — while actual removal of definition paragraphs from the output
//! happens later during regular block parsing via
//! [`Parser::try_parse_definition_node`].

use crate::parser::fast_trim::FastTrim;
use compact_str::CompactString;
use ox_content_ast::{Definition, Node, Span};
use rustc_hash::FxHashMap;

use super::Parser;
use super::line_scan::{is_line_ending_byte, line_terminator_end};
#[allow(unused_imports)]
use crate::{profile_span, profile_span_detail};

mod scan;

use scan::{is_possible_label, line_end_if_blank_after, next_blank_line, skip_ws_one_newline};
// The block quote collector and the fused pre-pass share the fence,
// paragraph-context, and quote-strip helpers.
pub(super) use scan::{closes_paragraph_context, fence_open, is_fence_close, strip_quote_markers};

#[derive(Debug)]
pub(super) struct ReferenceDef<'a> {
    pub url: &'a str,
    pub title: Option<&'a str>,
}

pub(super) type ReferenceMap<'a> = FxHashMap<CompactString, ReferenceDef<'a>>;

/// One parsed definition and the bytes it consumed.
pub(super) struct ParsedDefinition<'a> {
    pub label: &'a str,
    pub url: &'a str,
    pub title: Option<&'a str>,
    pub consumed: usize,
}

/// Longest label the ASCII fast path normalizes on the stack.
const ASCII_LABEL_BUFFER: usize = 128;

/// [`Parser::normalize_reference_label`] for short ASCII labels: lowercase
/// and collapse whitespace into a stack buffer, then build the key once.
/// The char-by-char path pushes every char through `CompactString::push`,
/// with its own capacity check and UTF-8 encoding, and runs
/// `char::to_lowercase` per char.
///
/// ASCII whitespace is exactly what `char::is_whitespace` accepts below
/// 0x80, and ASCII lowercasing is `to_lowercase` there, so the result is
/// the same.
fn normalize_ascii_label(label: &str) -> Option<CompactString> {
    let bytes = label.as_bytes();
    if bytes.len() > ASCII_LABEL_BUFFER || !bytes.is_ascii() {
        return None;
    }
    let mut buffer = [0u8; ASCII_LABEL_BUFFER];
    let mut len = 0;
    let mut pending_space = false;
    for &byte in bytes {
        if matches!(byte, b' ' | b'\t' | b'\n' | 0x0B | 0x0C | b'\r') {
            pending_space = len > 0;
        } else {
            if pending_space {
                buffer[len] = b' ';
                len += 1;
                pending_space = false;
            }
            buffer[len] = byte.to_ascii_lowercase();
            len += 1;
        }
    }
    // Only ASCII bytes were written.
    std::str::from_utf8(&buffer[..len]).ok().map(CompactString::from)
}

/// The general form of [`Parser::normalize_reference_label`].
fn normalize_label_chars(label: &str) -> CompactString {
    let mut out = CompactString::default();
    let mut pending_space = false;
    for ch in label.chars() {
        if ch.is_whitespace() {
            pending_space = !out.is_empty();
        } else {
            if pending_space {
                out.push(' ');
                pending_space = false;
            }
            for lowered in ch.to_lowercase() {
                // Case folding (not just lowercasing): the sharp s
                // folds to "ss", so [SS] and [ẞ] label-match.
                if lowered == 'ß' {
                    out.push_str("ss");
                } else {
                    out.push(lowered);
                }
            }
        }
    }
    out
}

impl<'a> Parser<'a> {
    /// Normalizes a reference label: trim, collapse internal whitespace to
    /// single spaces, lowercase (approximating Unicode case fold).
    pub(super) fn normalize_reference_label(label: &str) -> CompactString {
        normalize_ascii_label(label).unwrap_or_else(|| normalize_label_chars(label))
    }

    pub(super) fn lookup_reference(&self, raw_label: &str) -> Option<&ReferenceDef<'a>> {
        let definitions = self.definitions.as_ref()?;
        if definitions.is_empty() || !is_possible_label(raw_label) {
            return None;
        }
        definitions.get(&Self::normalize_reference_label(raw_label))
    }

    /// Parses a single definition at the start of `text`. `text` must not
    /// span a blank line (callers cut at paragraph boundaries).
    pub(super) fn parse_reference_definition(&self, text: &'a str) -> Option<ParsedDefinition<'a>> {
        profile_span_detail!("parser::reference_definition_scan");
        let bytes = text.as_bytes();
        let mut i = 0;
        while i < bytes.len() && bytes[i] == b' ' {
            i += 1;
        }
        if i > 3 || bytes.get(i) != Some(&b'[') {
            return None;
        }

        let label_start = i + 1;
        let mut j = label_start;
        loop {
            if j - label_start > 1000 {
                return None;
            }
            match bytes.get(j)? {
                b'\\' if bytes.get(j + 1).is_some_and(u8::is_ascii_punctuation) => j += 2,
                b']' => break,
                b'[' => return None,
                _ => j += 1,
            }
        }
        let label = &text[label_start..j];
        if label.trim_ws().is_empty() {
            return None;
        }
        // With footnotes enabled, `[^label]:` belongs to the footnote
        // parser; treating it as a link reference here would turn every
        // `[^label]` in the document into a link.
        if self.options.footnotes && label.starts_with('^') {
            return None;
        }
        if bytes.get(j + 1) != Some(&b':') {
            return None;
        }

        let dest_start = skip_ws_one_newline(bytes, j + 2)?;
        let (raw_url, after_dest, url_needs_unescape) =
            super::inline::parse_link_destination(text, dest_start)?;
        if raw_url.is_empty() && bytes.get(dest_start) != Some(&b'<') {
            return None;
        }

        // End of the destination line, in case the title turns out absent
        // or invalid: only spaces/tabs may follow on that line.
        let dest_line_end = line_end_if_blank_after(bytes, after_dest);

        let mut k = after_dest;
        let mut ws_between = false;
        while matches!(bytes.get(k), Some(b' ' | b'\t')) {
            k += 1;
            ws_between = true;
        }
        let title_on_next_line = bytes.get(k).is_some_and(|byte| is_line_ending_byte(*byte));
        if title_on_next_line {
            k = line_terminator_end(bytes, k);
            ws_between = true;
            while matches!(bytes.get(k), Some(b' ' | b'\t')) {
                k += 1;
            }
        }

        if ws_between
            && let Some((raw_title, after_title)) = super::inline::parse_link_title(text, k)
            && let Some(end) = line_end_if_blank_after(bytes, after_title)
        {
            return Some(ParsedDefinition {
                label,
                url: if url_needs_unescape {
                    self.unescape_reference_component(raw_url)
                } else {
                    raw_url
                },
                title: Some(self.unescape_reference_component(raw_title)),
                consumed: end,
            });
        }

        // No (valid) title: the definition is still good if its
        // destination line ends cleanly.
        let end = dest_line_end?;
        Some(ParsedDefinition {
            label,
            url: if url_needs_unescape {
                self.unescape_reference_component(raw_url)
            } else {
                raw_url
            },
            title: None,
            consumed: end,
        })
    }

    /// Consumes one definition at the current block position, emitting the
    /// AST node. Returns `None` when the position does not start a
    /// definition (the caller falls through to paragraph parsing).
    pub(super) fn try_parse_definition_node(&mut self) -> Option<Node<'a>> {
        profile_span!("parser::parse_reference_def");
        let start = self.position;
        // Definitions cannot contain blank lines; cut the candidate region
        // at the next one so the destination/title scanners stay in
        // paragraph bounds. Consecutive definitions share that boundary, so
        // reuse the last one rather than re-scanning to it per definition —
        // that scan is what made a definition-only document quadratic.
        let region_end = self.definition_region_end(start);
        let parsed = self.parse_reference_definition(&self.source[start..region_end])?;

        let identifier =
            self.allocator.alloc_str(Self::normalize_reference_label(parsed.label).as_str());
        let end = start + parsed.consumed;
        self.position = end;
        Some(Node::Definition(self.allocator.boxed(Definition {
            identifier,
            label: Some(parsed.label),
            url: parsed.url,
            title: parsed.title,
            span: Span::new(start as u32, end as u32),
        })))
    }

    /// Position of the first blank line at or after `start`, reusing the
    /// previous scan whenever `start` falls inside the window it covered.
    fn definition_region_end(&mut self, start: usize) -> usize {
        if let Some((scanned_from, blank_line)) = self.definition_region
            && (scanned_from..=blank_line).contains(&start)
        {
            // No blank line lies in `scanned_from..blank_line`, so the first
            // one at or after any `start` in that window is the same one.
            return blank_line;
        }
        let blank_line = next_blank_line(self.source.as_bytes(), start);
        self.definition_region = Some((start, blank_line));
        blank_line
    }

    fn unescape_reference_component(&self, raw: &'a str) -> &'a str {
        self.unescape_link_component(raw)
    }
}

#[cfg(test)]
mod ascii_label_tests {
    use super::{normalize_ascii_label, normalize_label_chars};

    #[test]
    fn ascii_fast_path_matches_the_char_path() {
        // Every ASCII byte, weighted toward whitespace and letters of both
        // cases, at lengths through the stack buffer.
        let alphabet: &[u8] = b"  \t\n\r\x0b\x0caAzZ09-_[]\\.!~\x7f\x01";
        let mut state = 0x9E37_79B9_7F4A_7C15u64;
        let mut storage = [0u8; 160];
        for len in 0..160usize {
            for _ in 0..50 {
                for slot in &mut storage[..len] {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    *slot = alphabet[(state % alphabet.len() as u64) as usize];
                }
                let label = std::str::from_utf8(&storage[..len]).expect("ASCII");
                match normalize_ascii_label(label) {
                    Some(fast) => assert_eq!(fast, normalize_label_chars(label), "{label:?}"),
                    None => assert!(len > 128, "{label:?}"),
                }
            }
        }
        for byte in 0u8..0x80 {
            let label = [b'a', byte, b'B'];
            let label = std::str::from_utf8(&label).expect("ASCII");
            assert_eq!(normalize_ascii_label(label), Some(normalize_label_chars(label)));
        }
        assert_eq!(normalize_ascii_label("Straße"), None);
    }
}
