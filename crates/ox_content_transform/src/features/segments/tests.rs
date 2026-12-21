use super::transform_markdown_text_segments;

fn mark(source: &str) -> String {
    transform_markdown_text_segments(source, |segment, out| {
        out.push_str(&segment.replace('x', "X"));
    })
    .unwrap_or_else(|| source.to_string())
}

#[test]
fn transforms_list_items_nested_with_four_spaces() {
    assert_eq!(mark("- item x\n    - nested x\n"), "- item X\n    - nested X\n");
    assert_eq!(mark("1. item x\n\tdeeper x\n"), "1. item X\n\tdeeper X\n");
}

#[test]
fn transforms_list_paragraphs_after_a_blank_line() {
    assert_eq!(mark("- item x\n\n    more x\n"), "- item X\n\n    more X\n");
    assert_eq!(
        mark("- item x\n    - nested x\n\n      nested para x\n"),
        "- item X\n    - nested X\n\n      nested para X\n"
    );
}

#[test]
fn transforms_indented_paragraph_continuation_lines() {
    assert_eq!(mark("Para x\n    continued x\n"), "Para X\n    continued X\n");
}

#[test]
fn keeps_indented_code_blocks_untouched() {
    assert_eq!(
        mark("Para x\n\n    code x\n\n    more x\n"),
        "Para X\n\n    code x\n\n    more x\n"
    );
    assert_eq!(mark("    code x\n"), "    code x\n");
    assert_eq!(mark("# Title x\n    code x\n"), "# Title X\n    code x\n");
    assert_eq!(mark("```\nx\n```\n    code x\n"), "```\nx\n```\n    code x\n");
    // Code inside a list item sits four columns past the item's content.
    assert_eq!(mark("- item x\n\n      code x\n"), "- item X\n\n      code x\n");
    // A paragraph after the list ends it, so top-level indentation is code again.
    assert_eq!(mark("- item x\n\nPara x\n\n    code x\n"), "- item X\n\nPara X\n\n    code x\n");
}

#[test]
fn keeps_indented_code_after_breaks_and_setext_headings() {
    assert_eq!(mark("---\n    code x\n"), "---\n    code x\n");
    assert_eq!(mark("* * *\n    code x\n"), "* * *\n    code x\n");
    assert_eq!(mark("Title x\n===\n    code x\n"), "Title X\n===\n    code x\n");
    assert_eq!(mark("Title x\n---\n    code x\n"), "Title X\n---\n    code x\n");
}

#[test]
fn interrupting_blocks_end_the_list() {
    assert_eq!(
        mark("- item x\n# Heading x\n\n    code x\n"),
        "- item X\n# Heading X\n\n    code x\n"
    );
    assert_eq!(mark("- item x\n---\n\n    code x\n"), "- item X\n---\n\n    code x\n");
}
