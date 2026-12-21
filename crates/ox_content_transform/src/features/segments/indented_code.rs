/// Decides, line by line, whether an indented line is an indented code block.
///
/// Four leading spaces (or a tab) alone do not make code: CommonMark does not
/// let an indented code block interrupt a paragraph, and inside a list item
/// the indentation is measured from the item's content column. Treating every
/// such line as code left nested list items (`    - [[Page]]`) and paragraph
/// continuation lines untransformed by the text features.
#[derive(Default)]
pub(super) struct IndentedCode {
    /// A paragraph (or other lazy-continuable text) is open, so an indented
    /// line continues it instead of starting code.
    paragraph_open: bool,
    /// The previous non-blank line was indented code.
    in_code: bool,
    /// Content column of the innermost list item that may still own lines.
    list_content: Option<usize>,
}

impl IndentedCode {
    /// Forget block context, e.g. after a fenced code block closes.
    pub(super) fn reset_paragraph(&mut self) {
        self.paragraph_open = false;
        self.in_code = false;
    }

    /// Feed the next line (without its line ending) and report whether it is
    /// part of an indented code block.
    pub(super) fn is_code(&mut self, line: &str) -> bool {
        if line.trim().is_empty() {
            self.paragraph_open = false;
            // Blank lines inside indented code keep the block going.
            return self.in_code;
        }

        let indent = indent_width(line);
        let text = &line[indent_bytes(line)..];
        // Headings and thematic breaks interrupt a paragraph, so they are
        // never lazy continuation lines of an open list paragraph.
        let is_break = indent < 4 && (is_atx_heading(text) || is_thematic_break(text));
        if let Some(content) = self.list_content
            && indent < content
            && (!self.paragraph_open || is_break)
        {
            // A line left of the item's content column after a block break,
            // or an interrupting block, ends the list (a new item marker
            // re-opens one below).
            self.list_content = None;
        }

        let base = self.list_content.unwrap_or(0);
        let code = indent >= base + 4 && !self.paragraph_open;
        self.in_code = code;
        if code {
            return true;
        }

        if is_break || (self.paragraph_open && indent < 4 && is_setext_underline(text)) {
            self.paragraph_open = false;
        } else if let Some(content) = list_item_content_column(line, indent) {
            self.list_content = Some(content);
            self.paragraph_open = true;
        } else {
            self.paragraph_open = true;
        }
        false
    }
}

fn indent_width(line: &str) -> usize {
    let mut width = 0usize;
    for byte in line.bytes() {
        match byte {
            b' ' => width += 1,
            b'\t' => width += 4 - width % 4,
            _ => break,
        }
    }
    width
}

fn indent_bytes(line: &str) -> usize {
    line.bytes().take_while(|byte| matches!(byte, b' ' | b'\t')).count()
}

fn is_atx_heading(text: &str) -> bool {
    let hashes = text.bytes().take_while(|byte| *byte == b'#').count();
    (1..=6).contains(&hashes) && text[hashes..].chars().next().is_none_or(char::is_whitespace)
}

fn is_thematic_break(text: &str) -> bool {
    let mut marker = None;
    let mut count = 0usize;
    for byte in text.trim_end().bytes() {
        match byte {
            b' ' | b'\t' => {}
            b'-' | b'*' | b'_' if marker.is_none_or(|m| m == byte) => {
                marker = Some(byte);
                count += 1;
            }
            _ => return false,
        }
    }
    count >= 3
}

fn is_setext_underline(text: &str) -> bool {
    let text = text.trim_end();
    text.bytes()
        .next()
        .is_some_and(|first| matches!(first, b'=' | b'-') && text.bytes().all(|byte| byte == first))
}

/// Content column of a list item opened on `line`, if it opens one.
fn list_item_content_column(line: &str, indent: usize) -> Option<usize> {
    let text = &line[indent_bytes(line)..];
    let bytes = text.as_bytes();
    let marker_len = match bytes.first()? {
        b'-' | b'*' | b'+' => 1,
        b'0'..=b'9' => {
            let digits = bytes.iter().take_while(|byte| byte.is_ascii_digit()).count();
            if digits > 9 || !matches!(bytes.get(digits), Some(b'.' | b')')) {
                return None;
            }
            digits + 1
        }
        _ => return None,
    };
    let after = &bytes[marker_len..];
    if after.is_empty() {
        return Some(indent + marker_len + 1);
    }
    if !matches!(after[0], b' ' | b'\t') {
        return None;
    }
    let spaces = after.iter().take_while(|byte| matches!(byte, b' ' | b'\t')).count();
    // Five or more spaces after the marker start indented code inside the
    // item, so the content column is one past the marker.
    let gap = if spaces > 4 || spaces == after.len() { 1 } else { spaces };
    Some(indent + marker_len + gap)
}
