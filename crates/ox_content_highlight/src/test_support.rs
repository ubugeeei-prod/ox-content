//! Helpers shared by this crate's test modules.

/// Asserts that `text` is painted with the token `capture` maps to.
///
/// The renderer coalesces neighbouring runs, so a token rarely has a span to
/// itself: `let ` and `x = ` are each one span. This looks for `text` as a
/// whole word inside a run of the right color rather than for a span holding
/// exactly `text`, which would pin how runs happen to be merged.
pub fn assert_text_has_capture_token(html: &str, text: &str, capture: &str) {
    let token = crate::theme::token_for(capture).expect(capture);
    let mut style = String::new();
    crate::theme::push_color(&mut style, token);
    let open = format!("<span style=\"{style}\">");

    let found = html.match_indices(&open).any(|(at, _)| {
        let body = &html[at + open.len()..];
        let run = visible_text(&body[..body.find("</span>").unwrap_or(body.len())]);
        run.match_indices(text).any(|(start, _)| {
            let word = |ch: char| ch.is_alphanumeric() || ch == '_';
            let before = run[..start].chars().next_back();
            let after = run[start + text.len()..].chars().next();
            let starts_word = text.chars().next().is_some_and(word);
            let ends_word = text.chars().next_back().is_some_and(word);
            let joins_before = starts_word && before.is_some_and(word);
            let joins_after = ends_word && after.is_some_and(word);
            !joins_before && !joins_after
        })
    });
    assert!(found, "missing {capture} token for {text:?}\n{html}");
}

/// Strips the generated markup and unescapes, leaving what a reader sees.
///
/// Highlighting may split a token across any number of spans, so the only
/// stable contract is that the visible text still equals the input. Asserting
/// on span boundaries instead would pin an implementation detail of whichever
/// grammar happens to be in use.
pub fn visible_text(html: &str) -> String {
    let mut text = String::new();
    let mut rest = html;
    while let Some(open) = rest.find('<') {
        text.push_str(&rest[..open]);
        let Some(close) = rest[open..].find('>') else { break };
        rest = &rest[open + close + 1..];
    }
    text.push_str(rest);
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}
