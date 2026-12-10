//! Syntax highlighting for Ox Content, backed by tree-sitter.
//!
//! This replaces a TextMate-grammar highlighter whose regex engine, not its
//! host language, was the bottleneck: on the documentation corpus's 176
//! TypeScript blocks (44 KB) a TextMate highlighter takes about 63–66 ms,
//! while tree-sitter takes **6 ms**. Parsing once and walking the tree beats
//! matching Oniguruma patterns line by line by an order of magnitude, and it
//! is why this crate exists.
//!
//! The emitted markup is `<pre class="ox-highlight css-variables">` with
//! `--octc-syntax-*` custom properties, so theme-color packages and the
//! code-annotation transforms keep working.
//!
//! ```
//! let html = ox_content_highlight::highlight_to_html("const a = 1;", "ts")
//!     .expect("typescript is supported");
//! assert!(html.starts_with("<pre class=\"ox-highlight css-variables\""));
//! ```

mod languages;
mod mdx;
mod notation;
mod query;
mod render;
mod theme;

#[cfg(test)]
mod capture_tests;
#[cfg(test)]
mod corpus_tests;
#[cfg(test)]
mod element_tests;
#[cfg(test)]
mod language_tests;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod tests;

pub use languages::supported_languages;
pub use notation::token_notation;

use tree_sitter_highlight::Highlighter;

/// Highlights `code` as `lang`, returning the full `<pre>` block.
///
/// Returns `None` when no grammar claims `lang`, which is the caller's signal
/// to emit the code unhighlighted — the same fallback the previous highlighter
/// took for a language it had not loaded.
#[must_use]
pub fn highlight_to_html(code: &str, lang: &str) -> Option<String> {
    if languages::is_plain(lang) {
        return Some(render::render_plain(code));
    }
    if languages::is_mdx(lang) {
        return mdx::highlight(code);
    }
    let config = languages::config_for(lang, code)?;
    let mut highlighter = Highlighter::new();
    // The closure is not redundant: passing `config_by_name` directly makes
    // inference tie the returned configuration's lifetime to the borrow of
    // `highlighter`, which then cannot outlive this call.
    #[allow(clippy::redundant_closure)]
    let events = highlighter
        .highlight(config, code.as_bytes(), None, |name| languages::config_by_name(name))
        .ok()?;
    // `configure` remaps every capture onto `CAPTURE_NAMES`, so a `Highlight`
    // indexes that list rather than the grammar's own capture names.
    render::render(code, events, |index| theme::CAPTURE_NAMES.get(index).copied())
}

/// The syntax tree `code` parses to as `lang`, one node per line.
///
/// A query is written against node kinds, and the only way to learn which
/// kinds a snippet produces is to look. Anonymous tokens are quoted, named
/// nodes are bare, and a leaf carries its source text.
#[doc(hidden)]
#[must_use]
pub fn syntax_tree(code: &str, lang: &str) -> Option<String> {
    let config = languages::config_for(lang, code)?;
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&config.language).ok()?;
    let tree = parser.parse(code, None)?;
    let mut out = String::new();
    let mut cursor = tree.walk();
    let mut depth = 0usize;
    loop {
        let node = cursor.node();
        for _ in 0..depth {
            out.push_str("  ");
        }
        if let Some(field) = cursor.field_name() {
            out.push_str(field);
            out.push_str(": ");
        }
        if node.is_named() {
            out.push_str(node.kind());
        } else {
            out.push('"');
            out.push_str(node.kind());
            out.push('"');
        }
        if node.child_count() == 0 && node.is_named() {
            out.push_str("  `");
            out.push_str(code.get(node.byte_range()).unwrap_or_default());
            out.push('`');
        }
        out.push('\n');
        if cursor.goto_first_child() {
            depth += 1;
            continue;
        }
        loop {
            if cursor.goto_next_sibling() {
                break;
            }
            if !cursor.goto_parent() {
                return Some(out);
            }
            depth -= 1;
        }
    }
}

/// Whether a fenced code block tagged `lang` will be highlighted.
#[must_use]
pub fn supports(lang: &str) -> bool {
    languages::is_plain(lang)
        || languages::is_mdx(lang)
        || languages::config_for(lang, "").is_some()
}
