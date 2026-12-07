//! GFM autolink extension edge cases.
//!
//! Split out of `inline.rs`: the autolink post-pass has its own boundary,
//! punctuation, and code-span rules, and they outgrew the file.

use ox_content_allocator::Allocator;
use ox_content_ast::Node;
use ox_content_parser::ParserOptions;

use super::parse_with_options;

#[test]
fn gfm_autolink_does_not_fire_inside_link_text() {
    let allocator = Allocator::new();
    let doc = parse_with_options(
        &allocator,
        "[visit www.example.com](https://real.example)",
        ParserOptions::gfm(),
    );

    match &doc.children[0] {
        Node::Paragraph(paragraph) => match &paragraph.children[0] {
            Node::Link(link) => {
                assert_eq!(link.url, "https://real.example");
                // GFM excludes link text from the autolink extension; a
                // nested Link here would render as invalid nested <a> tags.
                assert!(
                    link.children.iter().all(|child| matches!(child, Node::Text(_))),
                    "link text must stay plain text, got {:?}",
                    link.children
                );
            }
            other => panic!("expected link, got {other:?}"),
        },
        other => panic!("expected paragraph, got {other:?}"),
    }
}

#[test]
fn gfm_autolink_still_fires_inside_strikethrough() {
    let allocator = Allocator::new();
    let doc = parse_with_options(&allocator, "~~see www.example.com~~", ParserOptions::gfm());

    match &doc.children[0] {
        Node::Paragraph(paragraph) => match &paragraph.children[0] {
            Node::Delete(delete) => {
                let link_count =
                    delete.children.iter().filter(|child| matches!(child, Node::Link(_))).count();
                // The root-level pass recurses into emphasis-like
                // containers, so the bare URL still links exactly once.
                assert_eq!(link_count, 1, "expected one autolink, got {:?}", delete.children);
            }
            other => panic!("expected strikethrough, got {other:?}"),
        },
        other => panic!("expected paragraph, got {other:?}"),
    }
}

#[test]
fn gfm_autolink_does_not_link_ampersand_only_code_spans() {
    let allocator = Allocator::new();
    let doc = parse_with_options(&allocator, "see `&str` and `&mut T`", ParserOptions::gfm());

    match &doc.children[0] {
        Node::Paragraph(paragraph) => {
            assert!(
                paragraph
                    .children
                    .iter()
                    .all(|child| matches!(child, Node::Text(_) | Node::InlineCode(_))),
                "ampersand in code must not start an autolink pass rewrite, got {:?}",
                paragraph.children
            );
        }
        other => panic!("expected paragraph, got {other:?}"),
    }
}

#[test]
fn gfm_autolink_url_query_ampersand_still_links() {
    let allocator = Allocator::new();
    let doc = parse_with_options(
        &allocator,
        "www.google.com/search?q=commonmark&hl=en",
        ParserOptions::gfm(),
    );

    match &doc.children[0] {
        Node::Paragraph(paragraph) => {
            let link = paragraph.children.iter().find_map(|child| match child {
                Node::Link(link) => Some(link),
                _ => None,
            });
            let link = link.expect("expected autolink");
            assert!(link.url.contains("google.com/search"), "got {}", link.url);
        }
        other => panic!("expected paragraph, got {other:?}"),
    }
}

#[test]
fn gfm_autolink_stops_at_cjk_sentence_punctuation() {
    // Japanese prose puts no space between a URL and the `。` that closes
    // the sentence, so scanning to whitespace swallowed the rest of it.
    for (source, expected) in [
        ("句点直後: https://example.com/foo。次の文。", "https://example.com/foo"),
        ("読点: https://example.com/qux、続き。", "https://example.com/qux"),
        ("全角: https://example.com/baz）です。", "https://example.com/baz"),
        ("感嘆: https://example.com/a！", "https://example.com/a"),
        ("鉤括弧: https://example.com/b」", "https://example.com/b"),
    ] {
        let allocator = Allocator::new();
        let doc = parse_with_options(&allocator, source, ParserOptions::gfm());

        match &doc.children[0] {
            Node::Paragraph(paragraph) => {
                let link = paragraph
                    .children
                    .iter()
                    .find_map(|child| match child {
                        Node::Link(link) => Some(link),
                        _ => None,
                    })
                    .expect("expected autolink");
                assert_eq!(link.url, expected, "source: {source}");
            }
            other => panic!("expected paragraph, got {other:?}"),
        }
    }
}

#[test]
fn gfm_autolink_keeps_non_ascii_iri_paths() {
    let allocator = Allocator::new();
    let doc = parse_with_options(
        &allocator,
        "https://ja.wikipedia.org/wiki/日本語 です。",
        ParserOptions::gfm(),
    );

    match &doc.children[0] {
        Node::Paragraph(paragraph) => match &paragraph.children[0] {
            Node::Link(link) => assert_eq!(link.url, "https://ja.wikipedia.org/wiki/日本語"),
            other => panic!("expected link, got {other:?}"),
        },
        other => panic!("expected paragraph, got {other:?}"),
    }
}

#[test]
fn smart_punctuation_output_stays_outside_following_gfm_autolink() {
    let cases = [
        (
            r#"The URL "https://example.com" is valid."#,
            "The URL “",
            "https://example.com",
            "” is valid.",
        ),
        (
            "The URL 'https://example.com' is valid.",
            "The URL ‘",
            "https://example.com",
            "’ is valid.",
        ),
        ("See https://example.com...", "See ", "https://example.com", "…"),
    ];

    for (source, before, href, after) in cases {
        let allocator = Allocator::new();
        let doc = parse_with_options(
            &allocator,
            source,
            ParserOptions { autolinks: true, smart_punctuation: true, ..Default::default() },
        );

        let Node::Paragraph(paragraph) = &doc.children[0] else {
            panic!("expected paragraph, got {:?}", doc.children[0]);
        };
        let [Node::Text(prefix), Node::Link(link), Node::Text(suffix)] =
            paragraph.children.as_slice()
        else {
            panic!("expected text, autolink, text for {source:?}, got {:?}", paragraph.children);
        };

        assert_eq!(prefix.value, before, "prefix for {source:?}");
        assert_eq!(link.url, href, "href for {source:?}");
        assert_eq!(link.children.iter().map(super::flatten_text).collect::<String>(), href);
        assert_eq!(suffix.value, after, "suffix for {source:?}");
    }
}

#[test]
fn literal_unicode_punctuation_stays_inside_gfm_autolink() {
    for (source, expected) in [
        ("https://example.com”", "https://example.com”"),
        ("https://example.com’", "https://example.com’"),
        ("https://example.com…", "https://example.com…"),
    ] {
        let allocator = Allocator::new();
        let doc = parse_with_options(
            &allocator,
            source,
            ParserOptions { autolinks: true, smart_punctuation: true, ..Default::default() },
        );

        let Node::Paragraph(paragraph) = &doc.children[0] else {
            panic!("expected paragraph, got {:?}", doc.children[0]);
        };
        let Node::Link(link) = &paragraph.children[0] else {
            panic!("expected autolink for {source:?}, got {:?}", paragraph.children);
        };

        assert_eq!(link.url, expected);
        assert_eq!(link.children.iter().map(super::flatten_text).collect::<String>(), expected);
    }
}

fn render_gfm(source: &str) -> String {
    let allocator = Allocator::new();
    let doc = parse_with_options(&allocator, source, ParserOptions::gfm());
    ox_content_renderer::HtmlRenderer::new()
        .render(&doc)
        .trim()
        .replace(r#" target="_blank" rel="noopener noreferrer""#, "")
}

#[test]
fn emphasis_delimiters_inside_a_gfm_autolink_stay_in_the_url() {
    // GFM spec "Autolinks (extension)": `*`, `_` and `~` may occur inside an
    // autolink and are only trimmed from its end (ubugeeei-prod/ox-content#1632).
    for (source, expected) in [
        (
            "https://x.com/_n13u_/status/2063108524587262130",
            r#"<p><a href="https://x.com/_n13u_/status/2063108524587262130">https://x.com/_n13u_/status/2063108524587262130</a></p>"#,
        ),
        (
            "see www.example.com/a_b_c/__d__/e now",
            r#"<p>see <a href="http://www.example.com/a_b_c/__d__/e">www.example.com/a_b_c/__d__/e</a> now</p>"#,
        ),
        (
            "https://example.com/*a*/b and *em*",
            r#"<p><a href="https://example.com/*a*/b">https://example.com/*a*/b</a> and <em>em</em></p>"#,
        ),
        // Trailing delimiters are not part of the URL and still pair.
        (
            "_https://example.com/_a_/b_",
            r#"<p><em><a href="https://example.com/_a_/b">https://example.com/_a_/b</a></em></p>"#,
        ),
        (
            "**https://example.com/_a_**",
            r#"<p><strong><a href="https://example.com/_a">https://example.com/_a</a>_</strong></p>"#,
        ),
        (
            "~~https://x.com/_a_/b~~",
            r#"<p><del><a href="https://x.com/_a_/b">https://x.com/_a_/b</a></del></p>"#,
        ),
    ] {
        assert_eq!(render_gfm(source), expected, "for {source:?}");
    }
}

#[test]
fn emphasis_still_splits_a_url_where_gfm_does_not_autolink() {
    let allocator = Allocator::new();
    // Link text is not autolinked, so its delimiters pair as before.
    let doc = parse_with_options(
        &allocator,
        "[https://x.com/_a_/b](https://y.example)",
        ParserOptions::gfm(),
    );
    let Node::Paragraph(paragraph) = &doc.children[0] else {
        panic!("expected paragraph, got {:?}", doc.children[0]);
    };
    let Node::Link(link) = &paragraph.children[0] else {
        panic!("expected link, got {:?}", paragraph.children);
    };
    assert!(
        link.children.iter().any(|child| matches!(child, Node::Emphasis(_))),
        "got {:?}",
        link.children
    );

    // With the extension off nothing guards the URL either.
    let doc = parse_with_options(&allocator, "https://x.com/_a_/b", ParserOptions::default());
    let Node::Paragraph(paragraph) = &doc.children[0] else {
        panic!("expected paragraph, got {:?}", doc.children[0]);
    };
    assert!(
        paragraph.children.iter().any(|child| matches!(child, Node::Emphasis(_))),
        "got {:?}",
        paragraph.children
    );
}

#[test]
fn emphasis_after_an_interrupted_gfm_url_still_pairs() {
    for (source, expected) in [
        (
            "https://example.com/a`x`*b*",
            r#"<p><a href="https://example.com/a">https://example.com/a</a><code>x</code><em>b</em></p>"#,
        ),
        (
            "https://x.com/&#32;*em*/b",
            r#"<p><a href="https://x.com/">https://x.com/</a> <em>em</em>/b</p>"#,
        ),
        (
            "https://x.com/&Tab;*em*/b",
            "<p><a href=\"https://x.com/\">https://x.com/</a>\t<em>em</em>/b</p>",
        ),
        (
            "https://x.com/?q=x&amp;_a_/b",
            r#"<p><a href="https://x.com/?q=x&amp;_a_/b">https://x.com/?q=x&amp;_a_/b</a></p>"#,
        ),
        (
            "https://x.com/a`x`https://y.com/_a_/b",
            r#"<p><a href="https://x.com/a">https://x.com/a</a><code>x</code><a href="https://y.com/_a_/b">https://y.com/_a_/b</a></p>"#,
        ),
    ] {
        assert_eq!(render_gfm(source), expected, "for {source:?}");
    }
}
