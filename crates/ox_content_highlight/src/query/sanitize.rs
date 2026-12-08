//! Rewriting the parts of a query that only an editor understands.
//!
//! Two of them fail silently here, as valid markup in the wrong colors:
//!
//! - **No-op captures.** Queries written for nvim-treesitter tag comments and
//!   strings `@comment @spell`. Tree-sitter keeps the *last* capture on a
//!   node, `@spell` is not a color, and the comment came out unhighlighted.
//! - **Editor-only predicates.** `#lua-match?` is evaluated by Neovim.
//!   Tree-sitter treats a predicate it does not know as satisfied, so
//!   `((identifier) @constant (#lua-match? @constant "^[A-Z_]+$"))` painted
//!   *every* identifier as a constant.

/// Captures that mean something to an editor and nothing to a renderer.
const EDITOR_CAPTURES: &[&str] = &["@spell", "@nospell", "@conceal"];

/// Rewrites the parts of `source` that only Neovim understands.
pub(super) fn sanitize(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    for line in source.lines() {
        let code = strip_editor_captures(line);
        if code.contains("lua-match?") {
            out.push_str(&rewrite_lua_match(&code));
        } else {
            out.push_str(&code);
        }
        out.push('\n');
    }
    out
}

fn strip_editor_captures(line: &str) -> String {
    let mut code = line.to_string();
    for capture in EDITOR_CAPTURES {
        while let Some(at) = code.find(capture) {
            let end = at + capture.len();
            // `@spellcheck` would be a different capture; only whole names go.
            let whole = code[end..]
                .chars()
                .next()
                .is_none_or(|ch| !(ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-')));
            if !whole {
                break;
            }
            code.replace_range(at..end, "");
        }
    }
    code
}

/// Turns `#lua-match? @x "%u%l+"` into `#match? @x "[A-Z][a-z]+"`.
fn rewrite_lua_match(line: &str) -> String {
    let renamed = line.replace("#not-lua-match?", "#not-match?").replace("#lua-match?", "#match?");
    let Some(open) = renamed.find('"') else { return renamed };
    let Some(close) = renamed.rfind('"') else { return renamed };
    if close <= open {
        return renamed;
    }
    let mut out = String::with_capacity(renamed.len() + 8);
    out.push_str(&renamed[..=open]);
    out.push_str(&lua_pattern_to_regex(&renamed[open + 1..close]));
    out.push_str(&renamed[close..]);
    out
}

/// Translates the Lua pattern classes queries actually use into regex.
fn lua_pattern_to_regex(pattern: &str) -> String {
    let mut out = String::with_capacity(pattern.len() + 8);
    let mut chars = pattern.chars();
    let mut in_class = false;
    while let Some(ch) = chars.next() {
        match ch {
            '[' => {
                in_class = true;
                out.push('[');
            }
            ']' => {
                in_class = false;
                out.push(']');
            }
            '%' => {
                let Some(next) = chars.next() else { break };
                let range = match next {
                    'u' => Some("A-Z"),
                    'l' => Some("a-z"),
                    'a' => Some("A-Za-z"),
                    'w' => Some("A-Za-z0-9"),
                    'd' => Some("0-9"),
                    's' => Some(" \\\\t"),
                    _ => None,
                };
                match range {
                    Some(range) if in_class => out.push_str(range),
                    Some(range) => {
                        out.push('[');
                        out.push_str(range);
                        out.push(']');
                    }
                    // `%.` escapes a magic character; the query string needs
                    // its own backslash escaped too.
                    None => {
                        out.push_str("\\\\");
                        out.push(next);
                    }
                }
            }
            _ => out.push(ch),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_editor_only_captures() {
        assert_eq!(sanitize("(comment) @comment @spell"), "(comment) @comment \n");
        assert_eq!(sanitize("(string) @nospell @string"), "(string)  @string\n");
        // A longer name that merely starts the same way is a different capture.
        assert_eq!(sanitize("(a) @spelling"), "(a) @spelling\n");
    }

    #[test]
    fn rewrites_lua_patterns_to_regex() {
        assert_eq!(
            sanitize("(#lua-match? @constant \"^[%u_][%u%d_]+$\")"),
            "(#match? @constant \"^[A-Z_][A-Z0-9_]+$\")\n",
        );
        assert_eq!(sanitize("(#lua-match? @type \"^%u%l\")"), "(#match? @type \"^[A-Z][a-z]\")\n");
        assert_eq!(sanitize("(#not-lua-match? @x \"^gl_%.\")"), "(#not-match? @x \"^gl_\\\\.\")\n");
    }
}
