//! One snapshot per language of how a representative sample tokenizes.
//!
//! A grammar's query is the part of this crate nobody reads: a grammar
//! upgrade can drop a capture, reorder two patterns or rename a node, and the
//! only symptom is a keyword that quietly stops being colored. Each sample in
//! `corpus/` exercises the constructs a language is recognised by, and its
//! snapshot records, token by token, what was painted and what was not.

use crate::languages::all_aliases;
use crate::test_support::visible_text;
use crate::{highlight_to_html, token_notation};

macro_rules! corpus {
    ($($lang:literal),* $(,)?) => {
        &[$(($lang, include_str!(concat!("../corpus/", $lang, ".txt")))),*]
    };
}

/// Every sample, by the fence tag it is highlighted as.
const CORPUS: &[(&str, &str)] = corpus![
    "asm",
    "astro",
    "bash",
    "batch",
    "bicep",
    "c",
    "cmake",
    "cpp",
    "csharp",
    "css",
    "dart",
    "diff",
    "dockerfile",
    "ejs",
    "elisp",
    "elixir",
    "elm",
    "erb",
    "erlang",
    "fish",
    "gdscript",
    "gleam",
    "glsl",
    "go",
    "graphql",
    "groovy",
    "haskell",
    "hcl",
    "heex",
    "html",
    "ini",
    "java",
    "javascript",
    "jinja",
    "json",
    "kdl",
    "kotlin",
    "less",
    "lua",
    "luau",
    "make",
    "markdown",
    "matlab",
    "mdx",
    "nginx",
    "nix",
    "nu",
    "perl",
    "php",
    "powershell",
    "prisma",
    "properties",
    "proto",
    "python",
    "r",
    "regex",
    "requirements",
    "ruby",
    "rust",
    "scala",
    "scheme",
    "scss",
    "solidity",
    "sql",
    "starlark",
    "svelte",
    "swift",
    "toml",
    "tsx",
    "typescript",
    "vimscript",
    "vue",
    "wgsl",
    "xml",
    "yaml",
    "zig",
];

#[test]
fn every_sample_tokenizes_as_recorded() {
    for (lang, code) in CORPUS {
        let html = highlight_to_html(code, lang).expect(lang);
        assert_eq!(visible_text(&html), *code, "lang={lang}");
        insta::assert_snapshot!(format!("corpus_{lang}"), token_notation(&html));
    }
}

#[test]
fn every_grammar_has_a_sample() {
    // `markdown_inline` is reachable only as an injection, never as a tag.
    let missing: Vec<&str> = all_aliases()
        .filter(|(_, aliases)| !aliases.is_empty())
        .filter(|(_, aliases)| !CORPUS.iter().any(|(lang, _)| aliases.contains(lang)))
        .map(|(name, _)| name)
        .collect();
    assert!(missing.is_empty(), "grammars with no sample in corpus/: {missing:?}");
}

#[test]
fn most_of_every_sample_is_painted() {
    // A query that stops matching leaves a sample at the foreground color.
    // Prose-heavy formats are exempt: most of a Markdown file is plain text.
    const PROSE: &[&str] = &["markdown", "diff", "requirements", "ini", "jinja", "ejs", "erb"];
    for (lang, code) in CORPUS {
        if PROSE.contains(lang) {
            continue;
        }
        let html = highlight_to_html(code, lang).expect(lang);
        let notation = token_notation(&html);
        let mut plain = 0usize;
        let mut painted = 0usize;
        let mut inside = false;
        let mut in_name = false;
        for ch in notation.chars() {
            match ch {
                '«' => {
                    inside = true;
                    in_name = true;
                }
                '|' if in_name => in_name = false,
                '»' => inside = false,
                _ if ch.is_whitespace() || in_name => {}
                _ if inside => painted += 1,
                _ => plain += 1,
            }
        }
        assert!(
            painted * 2 >= plain,
            "{lang}: only {painted} of {} characters are painted\n{notation}",
            painted + plain,
        );
    }
}
