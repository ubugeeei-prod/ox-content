//! Top-level statement boundaries in a block of module source.

use super::cursor::Cursor;

/// One top-level statement in a block of module source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EsmStatement {
    /// Byte range in the scanned source, without surrounding whitespace.
    pub start: usize,
    pub end: usize,
    /// Whether the statement is an `import` or `export`.
    pub is_esm: bool,
}

/// Splits module source into top-level statements, ending each at a `;` or a
/// line break outside brackets, strings and comments — the same naive rule the
/// parser uses to close an MDX `import` / `export`. Nothing is evaluated. Used
/// to check that a component `<script>` holds only module syntax.
pub fn split_statements(source: &str) -> Vec<EsmStatement> {
    let mut statements = Vec::new();
    let mut cursor = Cursor::new(source);
    loop {
        cursor.skip_ws_and_comments();
        if cursor.is_eof() {
            break;
        }
        let start = cursor.position();
        let is_esm = cursor.eat_keyword("import") || cursor.eat_keyword("export");
        let end = statement_end(source, cursor.position());
        statements.push(EsmStatement {
            start,
            end: start + source[start..end].trim_end().len(),
            is_esm,
        });
        cursor = Cursor::at(source, end);
    }
    statements
}

fn statement_end(source: &str, from: usize) -> usize {
    #[derive(Clone, Copy, PartialEq)]
    enum State {
        Code,
        Quote(u8),
        LineComment,
        BlockComment,
    }
    let bytes = source.as_bytes();
    let (mut i, mut depth, mut state) = (from, 0u32, State::Code);
    while i < bytes.len() {
        let b = bytes[i];
        match state {
            State::Code => match b {
                b'{' | b'(' | b'[' => depth += 1,
                b'}' | b')' | b']' => depth = depth.saturating_sub(1),
                b'\'' | b'"' | b'`' => state = State::Quote(b),
                b'/' if bytes.get(i + 1) == Some(&b'/') => state = State::LineComment,
                b'/' if bytes.get(i + 1) == Some(&b'*') => {
                    state = State::BlockComment;
                    i += 1;
                }
                b';' if depth == 0 => return i + 1,
                b'\n' if depth == 0 => return i,
                _ => {}
            },
            State::Quote(quote) => {
                if b == b'\\' {
                    i += 1;
                } else if b == quote {
                    state = State::Code;
                }
            }
            State::LineComment => {
                if b == b'\n' {
                    if depth == 0 {
                        return i;
                    }
                    state = State::Code;
                }
            }
            State::BlockComment => {
                if b == b'*' && bytes.get(i + 1) == Some(&b'/') {
                    state = State::Code;
                    i += 1;
                }
            }
        }
        i += 1;
    }
    bytes.len()
}
