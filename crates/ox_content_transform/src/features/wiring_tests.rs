use super::*;

fn replace_wiki_links(source: &str, options: &ResolvedWikiLinkOptions, out: &mut String) {
    let headings = wiki::LocalHeadings::default();
    wiki::replace_wiki_links(source, options, || &headings, out);
}

#[test]
fn wiki_links_become_markdown_links() {
    let options = ResolvedWikiLinkOptions { base_url: "/docs/".to_string() };
    let mut out = String::new();
    replace_wiki_links("See [[Guide Page#Install|the guide]].", &options, &mut out);
    assert_eq!(out, "See [the guide](/docs/Guide%20Page#install).");
}

#[test]
fn wiki_links_leave_the_inline_toc_directive_alone() {
    // `[[toc]]` is the renderer's in-body outline directive. Rewriting it
    // put a link to a page named "toc" where the outline belonged, so the
    // two features could not be enabled together.
    let options = ResolvedWikiLinkOptions { base_url: "/docs/".to_string() };

    for source in ["[[toc]]", "[[TOC]]", "[[ Toc ]]"] {
        let mut out = String::new();
        replace_wiki_links(source, &options, &mut out);
        assert_eq!(out, source);
    }

    // A page really named `toc` is still linkable, and the embed form is
    // not the directive.
    let mut out = String::new();
    replace_wiki_links("[[toc|Contents]] ![[toc]]", &options, &mut out);
    assert_eq!(out, "[Contents](/docs/toc) ![toc](/docs/toc)");
}

#[test]
fn escaped_wiki_brackets_stay_literal() {
    let options = ResolvedWikiLinkOptions { base_url: "/docs/".to_string() };
    for (source, expected) in [
        (r"\[[Page]]", r"\[[Page]]"),
        (r"\![[Page]]", r"\![Page](/docs/Page)"),
        (r"\\[[Page]]", r"\\[Page](/docs/Page)"),
        (r"\[[A]] then [[B]]", r"\[[A]] then [B](/docs/B)"),
    ] {
        let mut out = String::new();
        replace_wiki_links(source, &options, &mut out);
        assert_eq!(out, expected, "{source}");
    }
}

#[test]
fn wiki_anchors_match_rendered_heading_ids() {
    let options = ResolvedWikiLinkOptions { base_url: "/docs/".to_string() };
    for (heading, target) in [
        (".env files", "[[Guide#.env files]]"),
        ("「設定」の例", "[[Guide#「設定」の例]]"),
        ("C++ / Rust", "[[Guide#C++ / Rust]]"),
    ] {
        let mut out = String::new();
        replace_wiki_links(target, &options, &mut out);
        let expected =
            format!("[Guide](/docs/Guide#{})", ox_content_renderer::slugify_heading(heading));
        assert_eq!(out, expected.replace(' ', "%20"), "{target}");
    }
    let mut out = String::new();
    replace_wiki_links("[[Guide#.env files]]", &options, &mut out);
    assert_eq!(out, "[Guide](/docs/Guide#env-files)");
}

#[test]
fn emoji_shortcodes_use_defaults_and_custom_values() {
    let options = ResolvedEmojiShortcodeOptions {
        custom: std::iter::once(("shipit".to_string(), "ship".to_string())).collect(),
    };
    let mut out = String::new();
    replace_emoji_shortcodes(":smile: :shipit: :octocat: :unknown:", &options, &mut out);
    assert_eq!(out, "\u{1F604} ship \u{1F431} :unknown:");
}

#[test]
fn extracts_docs_test_blocks_by_meta() {
    let blocks = extract_docs_tests(
        "```ts test\nexpect(1).toBe(1)\n```\n```js\nnoop()\n```",
        Some(&crate::DocsTestOptions {
            enabled: Some(true),
            languages: None,
            require_meta: Some(true),
        }),
    );
    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0].language, "ts");
}

#[test]
fn lints_code_block_trailing_spaces() {
    let diagnostics = lint_code_blocks(
        "```ts\nconst x = 1;  \n```",
        Some(&crate::CodeBlockLintOptions {
            enabled: Some(true),
            languages: None,
            require_language: Some(false),
            trailing_spaces: Some(true),
        }),
    );
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].line, 2);
}
