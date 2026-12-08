use super::*;

fn reference(text: &str, query: bool) -> Vec<String> {
    fn flush(current: &mut String, tokens: &mut Vec<String>, query: bool) {
        if current.is_empty() {
            return;
        }
        let normalized = current.to_lowercase();
        if query || (normalized.len() >= 2 && !is_stopword(&normalized)) {
            tokens.push(normalized);
        }
        current.clear();
    }
    let mut tokens = Vec::new();
    let mut current = String::new();
    for c in text.chars() {
        if is_cjk_char(c) {
            flush(&mut current, &mut tokens, query);
            tokens.push(c.to_string());
        } else if c.is_alphanumeric() || c == '_' {
            current.push(c);
        } else {
            flush(&mut current, &mut tokens, query);
        }
    }
    flush(&mut current, &mut tokens, query);
    tokens
}

fn check(text: &str) {
    assert_eq!(tokenize(text), reference(text, false), "index {text:?}");
    assert_eq!(tokenize_query(text), reference(text, true), "query {text:?}");
}

#[test]
fn all_ascii_boundary_pairs_and_stopword_case_variants() {
    for a in 0u8..=127 {
        for b in 0u8..=127 {
            let text = format!("prefix{}{}SUFFIX_0123", char::from(a), char::from(b));
            check(&text);
        }
    }
    for word in ["a", "an", "and", "the", "what", "other", "render", "x", "_"] {
        check(word);
        check(&word.to_uppercase());
        check(&format!("..{}\n{}", word, word.to_uppercase()));
    }
}

#[test]
fn mixed_scripts_and_long_ascii_prefixes_keep_unicode_semantics() {
    for text in [
        "",
        "ABC日本語def",
        "İ I i ı",
        "naïveté café Straße",
        "😀🚀abc_def",
        "e\u{301} e\u{301}x",
        "한글 カタカナ ひらがな",
        "a\0b\tTHE\r\npackage",
    ] {
        check(text);
    }
    check(&format!("{}日本語 ABC", "configuration ".repeat(1000)));
    check(&format!("naïveté {}", "configuration ".repeat(1000)));
}

#[test]
fn ascii_end_samples_never_skip_validation_of_the_middle() {
    let ascii = "aB_ ".repeat(64);
    for at in 0..=ascii.len() {
        let mut mixed = ascii.clone();
        mixed.insert_str(at, "é日本語");
        check(&mixed);
    }
}
