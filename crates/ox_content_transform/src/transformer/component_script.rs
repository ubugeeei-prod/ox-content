//! A document's component `<script>` block.
//!
//! ```md
//! <script>
//! import Counter from "../components/Counter.vue" with { island: "visible" }
//! </script>
//!
//! ---
//! title: Getting Started
//! ---
//!
//! <Counter />
//! ```
//!
//! The block holds the page's component imports, the way a single-file
//! component does. It may sit before or after the frontmatter. Inside it only
//! `import` / `export` statements are allowed; they are exactly the module
//! syntax MDX already accepts as bare lines, so instead of a second code path
//! the block is turned into those lines: the `<script>` / `</script>` tags are
//! overwritten with spaces, leaving every byte (and UTF-16) offset where it was.
//!
//! Only a bare `<script>` (or one whose only attribute is `lang`) whose first
//! statement is an `import` / `export` counts. `<script type="module">`,
//! `<script src>`, and a script that starts with ordinary code stay raw HTML.

use crate::mdx_metadata::split_statements;

/// Byte ranges of a component script within a source string.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ComponentScript {
    /// Start of the `<script` tag.
    pub start: usize,
    /// End of the opening tag (just past `>`).
    pub open_end: usize,
    /// Start of `</script>`.
    pub close_start: usize,
    /// End of the line holding `</script>`, including its line break.
    pub end: usize,
}

const CLOSE_TAG: &str = "</script>";

/// Finds a component script that begins the source at `from`, after blank
/// lines and up to three spaces of indentation.
pub(super) fn find_component_script(source: &str, from: usize) -> Option<ComponentScript> {
    let start = from + leading_blank(&source[from..]);
    let rest = &source[start..];
    let after_name = rest.strip_prefix("<script")?;
    let open_len = opening_tag_len(after_name)?;
    let open_end = start + "<script".len() + open_len;
    let close_start = open_end + source[open_end..].find(CLOSE_TAG)?;
    let after_close = close_start + CLOSE_TAG.len();
    let line_rest = &source[after_close..];
    let line_len = line_rest.find('\n').map_or(line_rest.len(), |at| at + 1);
    if !line_rest[..line_len].trim().is_empty() {
        return None;
    }

    let body = &source[open_end..close_start];
    if !split_statements(body).first().is_some_and(|statement| statement.is_esm) {
        return None;
    }

    Some(ComponentScript { start, open_end, close_start, end: after_close + line_len })
}

/// Whitespace before the tag: whole blank lines, then at most three spaces so a
/// four-space indent stays an indented code block.
fn leading_blank(source: &str) -> usize {
    let mut line_start = 0;
    for (index, byte) in source.bytes().enumerate() {
        match byte {
            b'\n' => line_start = index + 1,
            b' ' | b'\t' | b'\r' => {}
            _ => break,
        }
    }
    let indent = source[line_start..].bytes().take_while(|byte| *byte == b' ').count();
    line_start + indent.min(3)
}

/// Length of the rest of the opening tag after `<script`, if its only
/// attribute is `lang`.
fn opening_tag_len(after_name: &str) -> Option<usize> {
    let close = after_name.find('>')?;
    let attributes = &after_name[..close];
    if attributes.contains('\n') {
        return None;
    }
    if !(attributes.is_empty() || attributes.starts_with([' ', '\t'])) {
        return None;
    }
    let attributes = attributes.trim();
    let only_lang = attributes.is_empty()
        || attributes.strip_prefix("lang=").is_some_and(|value| {
            let value = value.trim_matches(['"', '\'']);
            !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_alphanumeric())
        });
    only_lang.then_some(close + 1)
}

/// Turns the component script at the start of `content` into bare module
/// lines, in place. Statements that are not `import` / `export` are blanked
/// too, and reported.
pub(super) fn blank_component_script(content: &mut String, errors: &mut Vec<String>) {
    let Some(script) = find_component_script(content, 0) else {
        return;
    };
    let body_range = script.open_end..script.close_start;
    let stray: Vec<_> = split_statements(&content[body_range.clone()])
        .into_iter()
        .filter(|statement| !statement.is_esm)
        .map(|statement| (body_range.start + statement.start, body_range.start + statement.end))
        .collect();

    for &(start, end) in &stray {
        errors.push(format!(
            "Component <script>: only `import` and `export` statements are allowed; ignored `{}`.",
            first_line(&content[start..end])
        ));
    }

    // Each range is either ASCII tag text or whole statements (char-aligned),
    // and every byte in it becomes an ASCII space, so the result stays UTF-8.
    let mut bytes = std::mem::take(content).into_bytes();
    blank(&mut bytes, script.start, script.open_end);
    blank(&mut bytes, script.close_start, script.close_start + CLOSE_TAG.len());
    for (start, end) in stray {
        blank(&mut bytes, start, end);
    }
    *content = String::from_utf8(bytes).unwrap_or_default();
}

fn blank(bytes: &mut [u8], start: usize, end: usize) {
    for byte in &mut bytes[start..end] {
        if !matches!(*byte, b'\n' | b'\r') {
            *byte = b' ';
        }
    }
}

fn first_line(text: &str) -> &str {
    let line = text.lines().next().unwrap_or("").trim();
    if line.len() > 60 { &line[..line.floor_char_boundary(60)] } else { line }
}

/// Moves frontmatter that follows a leading component script to the top, so
/// the ordinary frontmatter split applies. Both segments keep their exact
/// text, so the body after them keeps its byte and UTF-16 offsets.
pub(super) fn hoist_frontmatter(source: &str) -> Option<String> {
    let script = find_component_script(source, 0)?;
    let fm_start = script.end + leading_blank_lines(&source[script.end..]);
    let frontmatter = &source[fm_start..];
    if !(frontmatter.starts_with("---\n") || frontmatter.starts_with("---\r\n")) {
        return None;
    }
    let close = frontmatter[3..].find("\n---")? + 3;
    let after_close = close + "\n---".len();
    let line_rest = &frontmatter[after_close..];
    let line_len = line_rest.find('\n').map_or(line_rest.len(), |at| at + 1);
    if !line_rest[..line_len].trim().is_empty() {
        return None;
    }
    let fm_end = fm_start + after_close + line_len;

    let mut hoisted = String::with_capacity(source.len());
    hoisted.push_str(&source[fm_start..fm_end]);
    if !hoisted.ends_with('\n') {
        // Frontmatter at the very end of the file: keep the split well-formed.
        return None;
    }
    hoisted.push_str(&source[..fm_start]);
    hoisted.push_str(&source[fm_end..]);
    Some(hoisted)
}

fn leading_blank_lines(source: &str) -> usize {
    let mut line_start = 0;
    for (index, byte) in source.bytes().enumerate() {
        match byte {
            b'\n' => line_start = index + 1,
            b' ' | b'\t' | b'\r' => {}
            _ => break,
        }
    }
    line_start
}

#[cfg(test)]
mod tests;
