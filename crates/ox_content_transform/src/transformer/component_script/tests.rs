use super::{find_component_script, hoist_frontmatter};
use crate::TransformOptions;
use crate::transformer::MarkdownTransformer;

fn mdx() -> MarkdownTransformer {
    MarkdownTransformer::from_options(&TransformOptions { mdx: Some(true), ..Default::default() })
}

const VOID_STYLE: &str = r#"<script>
import Counter from "../components/Counter.vue" with { island: "visible" }
</script>

---
title: Getting Started
description: Learn how to use Void
---

# Getting Started

Welcome to Void. Here's an interactive demo:

<Counter />
"#;

#[test]
fn script_before_frontmatter_reads_both_and_hydrates_on_visible() {
    let result = mdx().transform(VOID_STYLE);

    assert!(result.errors.is_empty(), "{:?}", result.errors);
    let frontmatter: serde_json::Value = serde_json::from_str(&result.frontmatter).unwrap();
    assert_eq!(frontmatter["title"], "Getting Started");
    assert_eq!(result.imports.len(), 1);
    assert_eq!(result.imports[0].source, "../components/Counter.vue");
    assert_eq!(result.imports[0].attribute("island"), Some("visible"));
    assert!(
        result.html.contains(r#"data-ox-island="Counter" data-ox-load="visible""#),
        "{}",
        result.html
    );
    assert!(!result.html.contains("script"), "{}", result.html);
    assert!(!result.html.contains("import"), "{}", result.html);
}

#[test]
fn script_after_frontmatter_works_the_same() {
    let source = "---\ntitle: T\n---\n<script lang=\"ts\">\nimport Chart from './Chart.vue' with { island: 'media', media: '(min-width: 40em)' }\nimport Plain from './Plain.vue'\n</script>\n\n<Chart />\n\n<Plain />\n";
    let result = mdx().transform(source);

    assert!(result.errors.is_empty(), "{:?}", result.errors);
    assert!(result.html.contains(
        r#"data-ox-island="Chart" data-ox-load="media" data-ox-media="(min-width: 40em)""#
    ));
    // No attribute: today's behaviour, the runtime default (eager).
    assert!(result.html.contains(r#"data-ox-island="Plain">"#), "{}", result.html);
}

#[test]
fn hoisting_keeps_the_body_at_its_original_offsets() {
    let hoisted = hoist_frontmatter(VOID_STYLE).unwrap();
    assert_eq!(hoisted.len(), VOID_STYLE.len());
    let body = VOID_STYLE.find("# Getting Started").unwrap();
    assert_eq!(&hoisted[body..], &VOID_STYLE[body..]);
    assert!(hoisted.starts_with("---\ntitle: Getting Started"));
}

#[test]
fn stray_statements_are_reported_and_left_out_of_the_page() {
    let source = "<script>\nimport A from './A.vue'\nconst secret = 1;\n</script>\n\n<A />\n";
    let result = mdx().transform(source);

    assert_eq!(result.errors.len(), 1, "{:?}", result.errors);
    assert!(result.errors[0].contains("const secret = 1"));
    assert!(!result.html.contains("secret"), "{}", result.html);
}

#[test]
fn unknown_strategies_are_reported_and_ignored() {
    let source =
        "<script>\nimport A from './A.vue' with { island: 'sometimes' }\n</script>\n\n<A />\n";
    let result = mdx().transform(source);

    assert_eq!(result.errors.len(), 1, "{:?}", result.errors);
    assert!(result.errors[0].contains("sometimes"));
    assert!(!result.html.contains("data-ox-load"), "{}", result.html);
}

#[test]
fn only_component_scripts_are_claimed() {
    for source in [
        "<script type=\"module\">\nimport x from './x.js'\n</script>\n",
        "<script src=\"./x.js\"></script>\n",
        "<script>\nconsole.log('runtime')\n</script>\n",
        "    <script>\nimport x from './x'\n</script>\n",
        "Intro\n\n<script>\nimport x from './x'\n</script>\n",
    ] {
        assert_eq!(find_component_script(source, 0), None, "{source}");
    }
    assert!(
        find_component_script("\n\n  <script>\n// note\nimport x from './x'\n</script>\n", 0)
            .is_some()
    );
}

#[test]
fn without_mdx_the_script_stays_html() {
    let source = "<script>\nimport A from './A.vue'\n</script>\n";
    let result = MarkdownTransformer::from_options(&TransformOptions::default()).transform(source);
    assert!(result.imports.is_empty());
    assert!(result.html.contains("<script>"), "{}", result.html);
}
