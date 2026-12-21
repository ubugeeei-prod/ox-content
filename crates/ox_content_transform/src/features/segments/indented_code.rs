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
    /// Content columns of the open list items, outermost first.
    lists: Vec<usize>,
}

impl IndentedCode {
    /// Forget block context, e.g. after a fenced code block closes.
    pub(super) fn reset_paragraph(&mut self) {
        self.paragraph_open = false;
        self.in_code = false;
    }

    /// Record a fenced code block opening on `line`: it closes the list items
    /// it is not indented into, and any open paragraph.
    pub(super) fn open_fence(&mut self, line: &str) {
        let matched = self.matched_items(indent_width(line));
        self.lists.truncate(matched);
        self.reset_paragraph();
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
        // The line belongs to the innermost list item whose content column
        // it reaches; block syntax is measured relative to that column.
        let matched = self.matched_items(indent);
        let base = matched.checked_sub(1).map_or(0, |item| self.lists[item]);
        let block_start = indent - base < 4;
        // Headings, thematic breaks and HTML comment blocks interrupt a
        // paragraph, so they are never lazy continuation lines.
        let is_break = block_start
            && (is_atx_heading(text) || is_thematic_break(text) || text.starts_with("<!--"));
        // A marker that would interrupt the paragraph of its own container
        // must be allowed to (bullet or `1.`, non-empty); otherwise the line
        // just continues the paragraph.
        let interrupts = self.paragraph_open && matched == self.lists.len();
        let marker = block_start
            .then(|| list_marker(text, indent))
            .flatten()
            .filter(|marker| !interrupts || marker.can_interrupt);

        if !self.paragraph_open || is_break || marker.is_some() {
            self.lists.truncate(matched);
        }

        let code = indent >= base + 4 && !self.paragraph_open;
        self.in_code = code;
        if code {
            return true;
        }

        if is_break || (self.paragraph_open && block_start && is_setext_underline(text)) {
            self.paragraph_open = false;
        } else if let Some(marker) = marker {
            self.open_item(text, marker);
        } else {
            self.paragraph_open = true;
        }
        false
    }

    fn matched_items(&self, indent: usize) -> usize {
        self.lists.iter().take_while(|content| **content <= indent).count()
    }

    /// Push the list item(s) opened by `marker` at the start of `text`, and
    /// open a paragraph only when the item's content is paragraph text.
    fn open_item(&mut self, mut text: &str, mut marker: Marker) {
        loop {
            self.lists.push(marker.content);
            if marker.empty || marker.code {
                self.paragraph_open = false;
                return;
            }
            text = &text[marker.rest..];
            if is_atx_heading(text) || is_thematic_break(text) || text.starts_with("<!--") {
                self.paragraph_open = false;
                return;
            }
            match list_marker(text, marker.content) {
                Some(nested) => marker = nested,
                None => {
                    self.paragraph_open = true;
                    return;
                }
            }
        }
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

struct Marker {
    /// Content column of the item.
    content: usize,
    /// Byte offset in the marker's text where the item content starts.
    rest: usize,
    /// Nothing follows the marker on its line.
    empty: bool,
    /// The content after the marker is indented code.
    code: bool,
    /// The marker may interrupt a paragraph (bullet or `1.`, non-empty).
    can_interrupt: bool,
}

/// The list item marker at the start of `text`, which sits at column `indent`.
fn list_marker(text: &str, indent: usize) -> Option<Marker> {
    let bytes = text.as_bytes();
    let (marker_len, starts_at_one) = match bytes.first()? {
        b'-' | b'*' | b'+' => (1, true),
        b'0'..=b'9' => {
            let digits = bytes.iter().take_while(|byte| byte.is_ascii_digit()).count();
            if digits > 9 || !matches!(bytes.get(digits), Some(b'.' | b')')) {
                return None;
            }
            (digits + 1, text[..digits].parse::<u32>() == Ok(1))
        }
        _ => return None,
    };
    let after = &bytes[marker_len..];
    if after.first().is_some_and(|byte| !matches!(byte, b' ' | b'\t')) {
        return None;
    }
    // Measure the gap in columns, expanding tabs to the next tab stop.
    let marker_col = indent + marker_len;
    let mut col = marker_col;
    let mut spaces = 0usize;
    for byte in after.iter().take_while(|byte| matches!(byte, b' ' | b'\t')) {
        col += if *byte == b'\t' { 4 - col % 4 } else { 1 };
        spaces += 1;
    }
    let empty = spaces == after.len();
    // Five or more columns after the marker start indented code inside the
    // item, so the content column is one past the marker.
    let code = !empty && col - marker_col > 4;
    let gap = if empty || code { 1 } else { col - marker_col };
    Some(Marker {
        content: marker_col + gap,
        rest: marker_len + spaces,
        empty,
        code,
        can_interrupt: starts_at_one && !empty,
    })
}
