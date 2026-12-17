use ox_content_allocator::Allocator;
use ox_content_incremental::{EditableMarkdown, IncrementalHtmlRenderer, IncrementalRenderOptions};
use ox_content_parser::{Parser, ParserOptions};
use ox_content_renderer::HtmlRenderer;

#[test]
fn patches_match_one_shot_after_length_and_structure_changes() {
    let mut source = String::from("# A\n\n日本語 **bold**\n\nlast\n\n# A\n");
    let mut editor = EditableMarkdown::new(source.clone(), ParserOptions::gfm()).unwrap();
    let mut html = editor.html().to_owned();
    assert!(editor.replace(6..7, "bad").is_err());
    assert!(editor.replace(0..usize::MAX, "bad").is_err());
    assert_eq!(editor.source(), source);
    for (old, new) in [
        ("日本語", "長い文章"),
        ("bold", "x"),
        ("last", "final text"),
        ("final", ""),
        ("# A", "# B"),
        ("text", "\n\n```"),
        ("長い文章", "[[toc]]"),
    ] {
        let start = source.find(old).unwrap();
        let range = start..start + old.len();
        source.replace_range(range.clone(), new);
        let patch = editor.replace(range, new).unwrap();
        if matches!(old, "日本語" | "bold" | "last") {
            assert!(patch.range.len() < html.len());
        }
        html.replace_range(patch.range, patch.replacement);
        let arena = Allocator::new();
        let doc = Parser::with_options(&arena, &source, ParserOptions::gfm()).parse().unwrap();
        assert_eq!(html, HtmlRenderer::new().render(&doc));
        assert_eq!(editor.source(), source);
        assert_eq!(editor.html(), html);
    }
}

#[test]
fn stream_reuse_drops_old_headings_and_html() {
    let mut renderer = IncrementalHtmlRenderer::default();
    for _ in 0..2 {
        renderer.append("# New", IncrementalRenderOptions::default()).unwrap();
        assert_eq!(renderer.finish().unwrap().html, "<h1 id=\"new\">New</h1>\n");
    }
}
