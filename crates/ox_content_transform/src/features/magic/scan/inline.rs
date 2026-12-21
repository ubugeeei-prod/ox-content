//! Inline spans the magic-link walk copies through untouched.

/// Copies the code span opened at `pos`, or only its backticks when nothing
/// closes it within the paragraph. An unmatched run is literal text in
/// CommonMark; copying to the end of the document instead left every later
/// magic link on the page unrendered.
///
/// `unclosed` is the shortest run already known to have no closer: a later
/// run at least that long would have closed it, so none exists and the
/// search is skipped. That keeps a page of stray backticks linear.
pub(super) fn copy_inline_code(
    source: &str,
    pos: usize,
    unclosed: &mut usize,
    out: &mut String,
) -> usize {
    let bytes = source.as_bytes();
    let ticks = count_repeated(bytes, pos, b'`');
    let literal = pos + ticks;
    let close = if ticks >= *unclosed { None } else { find_closing_ticks(bytes, literal, ticks) };
    let Some(close) = close else {
        *unclosed = (*unclosed).min(ticks);
        out.push_str(&source[pos..literal]);
        return literal;
    };
    if spans_blank_line(&bytes[literal..close]) {
        out.push_str(&source[pos..literal]);
        return literal;
    }
    let end = close + ticks;
    out.push_str(&source[pos..end]);
    end
}

/// Whether `bytes` contain a blank line, which ends the paragraph (and with
/// it any code span) before the closing backticks.
fn spans_blank_line(bytes: &[u8]) -> bool {
    // The first part ends the opening line and the last starts the closing
    // one; only the parts between two newlines are whole lines.
    let mut lines = bytes.split(|byte| *byte == b'\n').skip(1).peekable();
    while let Some(line) = lines.next() {
        if lines.peek().is_none() {
            return false;
        }
        if line.iter().all(|byte| matches!(byte, b' ' | b'\t' | b'\r')) {
            return true;
        }
    }
    false
}

fn find_closing_ticks(bytes: &[u8], from: usize, count: usize) -> Option<usize> {
    let mut cursor = from;
    while cursor < bytes.len() {
        let relative = memchr::memchr(b'`', &bytes[cursor..])?;
        let start = cursor + relative;
        if count_repeated(bytes, start, b'`') >= count {
            return Some(start);
        }
        cursor = start + 1;
    }
    None
}

fn count_repeated(bytes: &[u8], start: usize, byte: u8) -> usize {
    bytes[start..].iter().take_while(|value| **value == byte).count()
}

/// Whether the text after a `<` starts a comment, an open or close tag, or an
/// autolink (`<https://…>`), which all keep their contents out of the walk.
/// A `<` that starts none of them (`a < b`) is text: treating it as a tag
/// skipped everything up to the next `>`, even paragraphs later.
pub(super) fn opens_markup(rest: &str) -> bool {
    if rest.starts_with("!--") {
        return true;
    }
    let name = rest.strip_prefix('/').unwrap_or(rest).as_bytes();
    if !name.first().is_some_and(u8::is_ascii_alphabetic) {
        return false;
    }
    let len = name
        .iter()
        .take_while(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_'))
        .count();
    match name.get(len) {
        None | Some(b'>' | b'/' | b' ' | b'\t' | b'\n' | b'\r') => true,
        // `<scheme:…>` autolink: no whitespace or `<` before the `>`.
        Some(b':') => name[len..]
            .iter()
            .find(|byte| matches!(byte, b'>' | b'<' | b' ' | b'\t' | b'\n' | b'\r'))
            .is_some_and(|byte| *byte == b'>'),
        _ => false,
    }
}
