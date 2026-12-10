use super::*;

fn kinds(code: &str) -> Vec<(Kind, &str)> {
    segments(code, &mut |_, _| Some(None))
        .into_iter()
        .map(|part| (part.kind, &code[part.range]))
        .collect()
}

#[test]
fn blocks_go_to_the_grammar_their_first_line_names() {
    let code = "import A from './a'\nexport const b = 1\n\n# Title\n\n<A />\n<A />\n\n{b}\n";
    assert_eq!(
        kinds(code),
        [
            (Kind::Esm, "import A from './a'\nexport const b = 1\n"),
            (Kind::Markdown, "\n# Title\n\n"),
            (Kind::Jsx, "<A />\n<A />\n"),
            (Kind::Markdown, "\n"),
            (Kind::Jsx, "{b}\n"),
        ]
    );
}

#[test]
fn fenced_code_stays_markdown_across_blank_lines() {
    let code = "```js\nconst a = 1\n\nimport x from 'y'\n<A />\n```\n\n<B />\n";
    assert_eq!(
        kinds(code),
        [
            (Kind::Markdown, "```js\nconst a = 1\n\nimport x from 'y'\n<A />\n```\n\n"),
            (Kind::Jsx, "<B />\n"),
        ]
    );
}

#[test]
fn only_a_block_start_is_classified() {
    let code = "Some prose\n<A />\nimport x\n";
    assert_eq!(kinds(code), [(Kind::Markdown, code)]);
}

#[test]
fn a_rejected_block_stays_markdown() {
    let code = "<https://example.com>\n\n<A />\n";
    let parts: Vec<_> =
        segments(code, &mut |_, text| (!text.starts_with("<https")).then_some(None))
            .into_iter()
            .map(|part| (part.kind, &code[part.range]))
            .collect();
    assert_eq!(parts, [(Kind::Markdown, "<https://example.com>\n\n"), (Kind::Jsx, "<A />\n")]);
}

#[test]
fn split_component_tags_are_completed_with_their_other_half() {
    let open = Wrap::candidates("<Callout type=\"tip\">\n");
    assert_eq!(open[1], Wrap { prefix: "<>".into(), suffix: "</Callout></>".into() });
    let close = Wrap::candidates("</Icons.Star>\n");
    assert_eq!(close[1], Wrap { prefix: "<><Icons.Star>".into(), suffix: "</>".into() });
    assert_eq!(Wrap::candidates("{x}").len(), 1);
}

#[test]
fn indented_code_and_words_are_not_esm() {
    assert_eq!(classify("    <A />"), Kind::Markdown);
    assert_eq!(classify("  import x from 'y'"), Kind::Markdown);
    assert_eq!(classify("important"), Kind::Markdown);
    assert_eq!(classify("exports are"), Kind::Markdown);
    assert_eq!(classify("import{a} from 'b'"), Kind::Esm);
    assert_eq!(classify("< 3"), Kind::Markdown);
    assert_eq!(classify("<>"), Kind::Jsx);
}
