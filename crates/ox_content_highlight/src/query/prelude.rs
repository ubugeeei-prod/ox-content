//! A baseline highlight for every token a grammar defines.
//!
//! Many shipped queries never mention `=`, `(` or a keyword the author's theme
//! happened not to color, so the same `=` was red in TypeScript and plain in
//! Rust. The patterns built here cover every anonymous token straight from
//! the grammar's symbol table. They are prepended to the shipped query, and
//! tree-sitter keeps the last matching pattern, so anything the grammar's own
//! query says about a token still wins.

use tree_sitter::Language;

use super::Recipe;

/// Words that are values rather than keywords in every language that has
/// them as tokens.
const CONSTANT_WORDS: &[&str] = &[
    "true",
    "false",
    "null",
    "nil",
    "none",
    "undefined",
    "True",
    "False",
    "None",
    "NULL",
    "TRUE",
    "FALSE",
    "nullptr",
    "NaN",
    "Inf",
    "NA",
];

/// Words that name the receiver.
const RECEIVER_WORDS: &[&str] = &["this", "self", "super", "Self"];

const BRACKETS: &[&str] = &["(", ")", "[", "]", "{", "}"];
const DELIMITERS: &[&str] = &[",", ";", ".", ":", "::"];
const OPERATOR_CHARS: &str = "+-*/%=<>!&|^~?:.";

/// What a token is, judged from its spelling alone.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    Keyword,
    Constant,
    Receiver,
    Operator,
    Bracket,
    Delimiter,
}

fn classify(token: &str) -> Option<Class> {
    if BRACKETS.contains(&token) {
        return Some(Class::Bracket);
    }
    if DELIMITERS.contains(&token) {
        return Some(Class::Delimiter);
    }
    if token.chars().all(|ch| OPERATOR_CHARS.contains(ch)) {
        return Some(Class::Operator);
    }
    if CONSTANT_WORDS.contains(&token) {
        return Some(Class::Constant);
    }
    if RECEIVER_WORDS.contains(&token) {
        return Some(Class::Receiver);
    }
    // A single letter is a string prefix (`r"…"`, `b'…'`) or a flag far more
    // often than it is a keyword.
    let word = token.len() > 1
        && token.chars().all(|ch| ch.is_ascii_alphabetic() || ch == '_')
        && token.chars().any(|ch| ch.is_ascii_alphabetic());
    word.then_some(Class::Keyword)
}

/// Writes `token` as a query string literal.
fn push_literal(out: &mut String, token: &str) {
    out.push('"');
    for ch in token.chars() {
        if matches!(ch, '"' | '\\') {
            out.push('\\');
        }
        out.push(ch);
    }
    out.push('"');
}

/// Baseline patterns for every anonymous token `language` defines.
///
/// Derived from the symbol table rather than written per grammar: a pattern
/// naming a token the grammar does not have is a query error, and a list kept
/// by hand goes stale the first time a grammar adds an operator.
pub(super) fn token_prelude(language: &Language, tokens: Recipe) -> String {
    let mut classes: [(Class, &str, Vec<&'static str>); 6] = [
        (Class::Keyword, "keyword", Vec::new()),
        (Class::Constant, "constant.builtin", Vec::new()),
        (Class::Receiver, "variable.builtin", Vec::new()),
        (Class::Operator, "operator", Vec::new()),
        (Class::Bracket, "punctuation.bracket", Vec::new()),
        (Class::Delimiter, "punctuation.delimiter", Vec::new()),
    ];

    for id in 0..language.node_kind_count() {
        let Ok(id) = u16::try_from(id) else { break };
        if language.node_kind_is_named(id) || !language.node_kind_is_visible(id) {
            continue;
        }
        let Some(token) = language.node_kind_for_id(id) else { continue };
        if token.is_empty() {
            continue;
        }
        let Some(class) = classify(token) else { continue };
        let wanted = match class {
            Class::Keyword | Class::Constant | Class::Receiver => tokens.keywords,
            Class::Operator => tokens.operators,
            Class::Bracket | Class::Delimiter => tokens.punctuation,
        };
        if !wanted {
            continue;
        }
        if let Some((_, _, list)) = classes.iter_mut().find(|(candidate, _, _)| *candidate == class)
        {
            // A grammar can list one spelling under several symbol ids.
            if !list.contains(&token) {
                list.push(token);
            }
        }
    }

    let mut out = String::new();
    for (_, capture, list) in &classes {
        if list.is_empty() {
            continue;
        }
        out.push('[');
        for token in list {
            push_literal(&mut out, token);
            out.push(' ');
        }
        out.push_str("] @");
        out.push_str(capture);
        out.push('\n');
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_tokens_by_spelling() {
        assert!(classify("(") == Some(Class::Bracket));
        assert!(classify("::") == Some(Class::Delimiter));
        assert!(classify("=>") == Some(Class::Operator));
        assert!(classify("...") == Some(Class::Operator));
        assert!(classify("return") == Some(Class::Keyword));
        assert!(classify("else_if") == Some(Class::Keyword));
        assert!(classify("true") == Some(Class::Constant));
        assert!(classify("self") == Some(Class::Receiver));
        // Quotes, sigils and string prefixes are structure a grammar's own
        // query has to place.
        for token in ["\"", "'", "`", "$", "#", "@", "\\", "r", "_", "${", "#include", "0x"] {
            assert!(classify(token).is_none(), "{token} should be left alone");
        }
    }

    #[test]
    fn literals_escape_quotes_and_backslashes() {
        let mut out = String::new();
        push_literal(&mut out, "\\");
        push_literal(&mut out, "a\"b");
        assert_eq!(out, "\"\\\\\"\"a\\\"b\"");
    }
}
