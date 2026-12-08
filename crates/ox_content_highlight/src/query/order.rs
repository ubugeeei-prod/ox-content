//! Restoring the precedence a query was written for.

/// Splits a query into its top-level patterns.
///
/// A pattern is one node expression — `(…)`, `[…]` or a bare `"token"` — and
/// the captures and quantifiers that trail it. Comments are dropped: they sit
/// between patterns and would otherwise travel with the wrong one.
fn top_level_patterns(source: &str) -> Vec<&str> {
    let bytes = source.as_bytes();
    let mut patterns = Vec::new();
    let mut start: Option<usize> = None;
    let mut depth = 0usize;
    let mut index = 0;

    while index < bytes.len() {
        match bytes[index] {
            b';' => {
                // A comment ends whatever pattern precedes it at the top level.
                if depth == 0
                    && let Some(from) = start.take()
                {
                    patterns.push(source[from..index].trim_end());
                }
                while index < bytes.len() && bytes[index] != b'\n' {
                    index += 1;
                }
                continue;
            }
            b'"' => {
                if depth == 0 {
                    if let Some(from) = start.take() {
                        patterns.push(source[from..index].trim_end());
                    }
                    start = Some(index);
                }
                index += 1;
                while index < bytes.len() && bytes[index] != b'"' {
                    index += if bytes[index] == b'\\' { 2 } else { 1 };
                }
            }
            b'(' | b'[' => {
                if depth == 0 {
                    if let Some(from) = start.take() {
                        patterns.push(source[from..index].trim_end());
                    }
                    start = Some(index);
                }
                depth += 1;
            }
            b')' | b']' => depth = depth.saturating_sub(1),
            _ => {}
        }
        index += 1;
    }
    if let Some(from) = start {
        patterns.push(source[from..].trim_end());
    }
    patterns
}

/// Reverses the order of a query's top-level patterns.
///
/// Tree-sitter's highlighter used to keep the first pattern matching a node
/// and now keeps the last. A grammar crate whose query still lists the
/// specific patterns first — Go's `(call_expression function: …) @function`
/// ahead of its catch-all `(identifier) @variable` — therefore resolves every
/// node to its most generic pattern. Reversing restores what the author wrote.
pub(super) fn reverse_patterns(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    for pattern in top_level_patterns(source).into_iter().rev() {
        out.push_str(pattern);
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_a_query_at_its_top_level_patterns() {
        let source = "; a comment (with parens)\n\
                      (call function: (identifier) @function)\n\
                      [\"(\" \")\"] @punctuation.bracket\n\
                      \"return\" @keyword ; trailing\n\
                      ((identifier) @constant (#match? @constant \"^[A-Z](\\\\d)\"))\n";
        assert_eq!(
            top_level_patterns(source),
            [
                "(call function: (identifier) @function)",
                "[\"(\" \")\"] @punctuation.bracket",
                "\"return\" @keyword",
                "((identifier) @constant (#match? @constant \"^[A-Z](\\\\d)\"))",
            ],
        );
    }

    #[test]
    fn reversing_puts_the_first_pattern_last() {
        assert_eq!(
            reverse_patterns("(a) @x\n(b) @y @z\n\"c\" @w\n"),
            "\"c\" @w\n(b) @y @z\n(a) @x\n",
        );
    }
}
