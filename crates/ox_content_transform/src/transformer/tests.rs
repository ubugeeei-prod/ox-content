use ox_content_allocator::Allocator;
use ox_content_parser::Parser;
use rustc_hash::FxHashMap;

use super::{
    MarkdownTransformer,
    frontmatter::{
        SourceOrigin, parse_frontmatter_with_origin, stringify_frontmatter,
        stringify_ordered_frontmatter,
    },
    toc::extract_toc,
};
use crate::{DefinitionListOptions, TransformOptions, WikiLinkOptions};

#[test]
fn transforms_markdown_with_frontmatter_and_toc() {
    let transformer = MarkdownTransformer::from_options(&TransformOptions {
        gfm: Some(true),
        toc_max_depth: Some(2),
        ..Default::default()
    });
    let result = transformer.transform("---\ntitle: Example\n---\n# Hello\n\nThis is a paragraph.");

    assert!(result.errors.is_empty());
    insta::assert_snapshot!(format!(
        "html:\n{}\nfrontmatter:\n{}",
        result.html, result.frontmatter
    ));
    assert_eq!(result.toc.len(), 1);
    assert_eq!(result.toc[0].slug, "hello");
}

#[test]
fn semantic_footnotes_option_reaches_the_renderer() {
    let transformer = MarkdownTransformer::from_options(&TransformOptions {
        gfm: Some(true),
        footnotes: Some(true),
        semantic_footnotes: Some(true),
        ..Default::default()
    });
    let result = transformer.transform("A[^note].\n\n[^note]: Body.\n");

    assert!(result.errors.is_empty(), "unexpected transform errors: {:?}", result.errors);
    assert!(
        result.html.contains("<section class=\"footnotes\" aria-label=\"Footnotes\">"),
        "{}",
        result.html
    );
    assert!(
        result.html.contains("<sup><a href=\"#fn-note\" id=\"fnref-note\">1</a></sup>"),
        "{}",
        result.html
    );
    assert!(!result.html.contains("class=\"footnote\""), "{}", result.html);
}

#[test]
fn mdx_transform_option_reaches_the_parser_and_renderer() {
    let transformer = MarkdownTransformer::from_options(&TransformOptions {
        mdx: Some(true),
        ..Default::default()
    });
    let result = transformer.transform("import Alert from './Alert'\n\n<Alert title=\"Hi\" />\n");

    assert!(result.errors.is_empty(), "unexpected transform errors: {:?}", result.errors);
    assert!(!result.html.contains("import Alert"));
    assert!(result.html.contains("data-ox-island=\"Alert\""), "{}", result.html);
    assert!(result.html.contains("&quot;Hi&quot;"), "{}", result.html);
    assert_eq!(result.imports.len(), 1);
    assert_eq!(result.imports[0].source, "./Alert");
    assert_eq!(result.components, vec!["Alert"]);
    assert!(result.exports.is_empty());
}

#[test]
fn mdx_renderer_handles_expression_props_and_nested_components() {
    let transformer = MarkdownTransformer::from_options(&TransformOptions {
        mdx: Some(true),
        gfm: Some(true),
        ..Default::default()
    });
    let result = transformer.transform(
        "import Card from './Card'\n\
         import { Badge } from './Badge'\n\
         export const count = 2\n\n\
         # MDX Edge\n\n\
         <Card title=\"Docs\" count={count} data-kind=\"guide\">\n\
         \n\
         **Bold** copy\n\
         \n\
         <Badge label=\"beta\" />\n\
         \n\
         </Card>\n\n\
         Text <Inline value={true} /> after.\n",
    );

    assert!(result.errors.is_empty(), "unexpected transform errors: {:?}", result.errors);
    assert_eq!(result.imports.len(), 2);
    assert_eq!(result.exports, vec!["count"]);
    assert_eq!(result.components, vec!["Card", "Badge", "Inline"]);
    insta::assert_snapshot!(result.html);
}

#[test]
fn leaves_non_frontmatter_documents_untouched() {
    let (content, frontmatter) = super::parse_frontmatter("# Hello");

    assert_eq!(content, "# Hello");
    assert!(frontmatter.is_empty());
}

#[test]
fn skips_frontmatter_extraction_when_disabled() {
    let source = "---\ntitle: Example\n---\n# Hello";
    let transformer = MarkdownTransformer::from_options(&TransformOptions {
        frontmatter: Some(false),
        ..Default::default()
    });
    let prepared = transformer.prepare_source(source);

    assert_eq!(prepared.content, source);
    assert!(prepared.frontmatter.is_empty());
}

#[test]
fn tracks_source_origin_after_frontmatter() {
    let prepared = parse_frontmatter_with_origin("---\ntitle: こんにちは\nemoji: 😀\n---\n# Hello");

    assert_eq!(prepared.content, "# Hello");
    assert_eq!(
        prepared.source_origin,
        SourceOrigin { byte_offset: 43, offset: 31, line: 5, column: 1 }
    );
}

#[test]
fn preserves_leading_blank_body_line_after_frontmatter() {
    let (content, frontmatter) = super::parse_frontmatter("---\ntitle: Blank\n---\n\n# Hello");

    assert_eq!(content, "\n# Hello");
    assert_eq!(frontmatter.get("title"), Some(&serde_json::json!("Blank")));
}

#[test]
fn stringifies_frontmatter_for_the_native_parser() {
    let frontmatter = FxHashMap::from_iter([
        ("permalink".to_string(), serde_json::json!("/blog/post")),
        ("title".to_string(), serde_json::json!("Post")),
    ]);
    let content = "\n# Post\n";
    let document = stringify_frontmatter(&frontmatter, content).unwrap();
    let (parsed_content, parsed_frontmatter) = super::parse_frontmatter(&document);

    assert_eq!(parsed_content, content);
    assert_eq!(parsed_frontmatter.get("permalink"), Some(&serde_json::json!("/blog/post")));
    assert_eq!(parsed_frontmatter.get("title"), Some(&serde_json::json!("Post")));
}

#[test]
fn stringifies_ordered_frontmatter_without_sorting_keys() {
    let frontmatter = serde_json::Map::from_iter([
        ("permalink".to_string(), serde_json::json!("/blog/post")),
        ("title".to_string(), serde_json::json!("Post")),
        ("date".to_string(), serde_json::json!("2026-09-13")),
        ("isPublished".to_string(), serde_json::json!(false)),
        ("lang".to_string(), serde_json::json!("en")),
    ]);

    let document = stringify_ordered_frontmatter(&frontmatter, "").unwrap();

    assert_eq!(
        document,
        "---\npermalink: /blog/post\ntitle: Post\ndate: 2026-09-13\nisPublished: false\nlang: en\n---\n"
    );
}

#[test]
fn stringifies_empty_frontmatter_without_touching_content() {
    let content = "\n# Body";
    let document = stringify_frontmatter(&FxHashMap::default(), content).unwrap();

    assert_eq!(document, content);
}

#[test]
fn heading_permalinks_default_off_keeps_html() {
    let off = MarkdownTransformer::from_options(&TransformOptions {
        gfm: Some(true),
        ..Default::default()
    })
    .transform("# Hello");
    let on = MarkdownTransformer::from_options(&TransformOptions {
        gfm: Some(true),
        heading_permalinks: Some(true),
        ..Default::default()
    })
    .transform("# Hello");

    assert_eq!(off.html, "<h1 id=\"hello\">Hello</h1>\n");
    assert!(on.html.contains("class=\"header-anchor\""), "{}", on.html);
    assert!(on.html.contains("href=\"#hello\""), "{}", on.html);
    assert_eq!(on.toc[0].slug, "hello");
}

#[test]
fn heading_permalinks_compose_with_explicit_ids() {
    let html = MarkdownTransformer::from_options(&TransformOptions {
        gfm: Some(true),
        heading_permalinks: Some(true),
        attributes: Some(crate::AttrsOptions { enabled: Some(true) }),
        ..Default::default()
    })
    .transform("## Title {#custom-id}")
    .html;

    assert!(html.contains("id=\"custom-id\""), "{html}");
    assert!(!html.contains("id=\"title-custom-id\""), "{html}");
    assert!(html.contains("class=\"header-anchor\""), "{html}");
    assert!(html.contains("href=\"#custom-id\""), "{html}");
    assert!(html.contains("Permalink to &quot;Title&quot;"), "{html}");
    assert!(!html.contains("{#custom-id}"), "{html}");
}

#[test]
fn same_page_wiki_links_prefer_exact_ids_then_heading_text() {
    let result = MarkdownTransformer::from_options(&TransformOptions {
        wiki_links: Some(crate::WikiLinkOptions::default()),
        heading_attributes: Some(true),
        ..Default::default()
    })
    .transform(concat!(
        "[[#Getting Started]] [[#Custom_ID]] [[#Overview]] [[#env-files-1]] [[#]]\n\n",
        "## Getting Started\n## Overview {#Custom_ID}\n## .env files\n## .env files\n",
    ));
    for id in ["getting-started", "Custom_ID", "env-files-1"] {
        assert!(result.html.contains(&format!("id=\"{id}\"")), "{}", result.html);
        assert!(result.html.contains(&format!("href=\"#{id}\"")), "{}", result.html);
    }
    assert_eq!(result.html.matches("href=\"#Custom_ID\"").count(), 2);
    assert!(result.html.contains("href=\"#\""));
}

#[test]
fn heading_attributes_reach_html_and_toc() {
    let result = MarkdownTransformer::from_options(&TransformOptions {
        gfm: Some(true),
        heading_attributes: Some(true),
        ..Default::default()
    })
    .transform("## Custom identifier {#custom-heading-id .highlight}");

    assert!(result.errors.is_empty(), "unexpected transform errors: {:?}", result.errors);
    assert_eq!(
        result.html,
        "<h2 id=\"custom-heading-id\" class=\"highlight\">Custom identifier</h2>\n"
    );
    assert_eq!(result.toc[0].text, "Custom identifier");
    assert_eq!(result.toc[0].slug, "custom-heading-id");
}

#[test]
fn toc_slugs_are_unique_and_match_heading_ids() {
    let allocator = Allocator::new();
    let doc = Parser::new(
        &allocator,
        "## Setup!\n## Setup?\n##\n## Node.js API via N-API\n## Detail tracing (`--detail`)",
    )
    .parse()
    .unwrap();

    let toc = extract_toc(&doc, 3, false);

    assert_eq!(toc[0].slug, "setup");
    assert_eq!(toc[1].slug, "setup-1");
    assert_eq!(toc[2].slug, "section");
    assert_eq!(toc[3].slug, "node-js-api-via-n-api");
    assert_eq!(toc[4].slug, "detail-tracing-detail");
}

#[test]
fn toc_slugs_count_headings_the_toc_leaves_out() {
    let transformer = MarkdownTransformer::from_options(&TransformOptions {
        gfm: Some(true),
        toc_max_depth: Some(2),
        ..Default::default()
    });
    for hidden in ["### Setup", "> ## Setup", "- ## Setup", "[^1]: ## Setup"] {
        let result = transformer.transform(&format!("{hidden}\n\n## Setup\n"));

        assert_eq!(result.toc.len(), 1, "{hidden}");
        assert_eq!(result.toc[0].slug, "setup-1", "{hidden}");
        assert!(result.html.contains(r#"<h2 id="setup-1">"#), "{}", result.html);
    }
}

#[test]
fn toc_slugs_count_headings_in_definition_lists() {
    let transformer = MarkdownTransformer::from_options(&TransformOptions {
        definition_lists: Some(DefinitionListOptions { enabled: Some(true) }),
        ..Default::default()
    });
    let result = transformer.transform("Term\n: Body\n\n    ## Setup\n\n## Setup\n");

    assert!(result.html.contains("<dd>"), "{}", result.html);
    assert_eq!(result.toc.len(), 1);
    assert!(result.html.contains(r#"<h2 id="setup-1">"#), "{}", result.html);
    assert_eq!(result.toc[0].slug, "setup-1");
}

#[test]
fn toc_slugs_count_only_the_footnotes_that_are_rendered() {
    // Semantic footnotes leave out later definitions of the same identifier.
    for (semantic, slug) in [(true, "setup-1"), (false, "setup-2")] {
        let transformer = MarkdownTransformer::from_options(&TransformOptions {
            gfm: Some(true),
            semantic_footnotes: Some(semantic),
            wiki_links: Some(WikiLinkOptions::default()),
            ..Default::default()
        });
        let result =
            transformer.transform("[[#Setup]]\n\n[^1]: ## Setup\n\n[^1]: ## Setup\n\n## Setup\n");

        assert_eq!(result.toc[0].slug, slug);
        assert!(result.html.contains(&format!(r#"<h2 id="{slug}">"#)), "{}", result.html);
        assert!(result.html.contains(&format!(r##"href="#{slug}""##)), "{}", result.html);
    }
}

#[test]
fn toc_entries_are_nested_in_rust() {
    let allocator = Allocator::new();
    let doc = Parser::new(&allocator, "## Guide\n### Install\n#### CLI\n## API").parse().unwrap();

    let toc = extract_toc(&doc, 4, false);

    assert_eq!(toc.len(), 2);
    assert_eq!(toc[0].slug, "guide");
    assert_eq!(toc[0].children[0].slug, "install");
    assert_eq!(toc[0].children[0].children[0].slug, "cli");
    assert_eq!(toc[1].slug, "api");
}

#[test]
fn hostile_user_content_returns_errors_or_html_without_aborting() {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    let transformer = MarkdownTransformer::from_options(&TransformOptions {
        gfm: Some(true),
        frontmatter: Some(true),
        ..Default::default()
    });
    let cases = [
        "---\ntitle: [broken\n---\nBody",
        "---\n{not: yaml\n---\n# Hi",
        &"> ".repeat(120),
        "*[unterminated",
        "```\nunclosed fence",
        "<!-- @include: ../../etc/passwd -->\n",
    ];

    for source in cases {
        let outcome = catch_unwind(AssertUnwindSafe(|| transformer.transform(source)));
        let result = outcome.unwrap_or_else(|_| panic!("transform aborted on {source:?}"));
        assert!(
            result.errors.iter().all(|error| !error.contains("panic")),
            "unexpected panic diagnostic for {source:?}: {:?}",
            result.errors
        );
    }
}
