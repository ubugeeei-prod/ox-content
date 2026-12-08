//! A reviewable text form of highlighted markup.
//!
//! Highlighted HTML is unreadable in a diff: every token is a `<span>` with an
//! inline `color:var(...)`. This rewrites a block as the source text with each
//! styled run wrapped in `«kind|text»`, so a snapshot shows at a glance which
//! words a grammar painted and which it left at the foreground color.

/// Rewrites a highlighted `<pre>` as `«kind|text»` runs, one line per line.
///
/// Text at the foreground color is written bare. `kind` is the token's
/// variable name without its `token-` prefix: `keyword`, `string`, `comment`
/// and so on.
#[must_use]
pub fn token_notation(html: &str) -> String {
    const SPAN: &str = "<span style=\"color:var(--octc-syntax-";
    const LINE: &str = "<span class=\"line\">";

    let mut out = String::with_capacity(html.len() / 2);
    let Some(code_start) = html.find("<code>").map(|at| at + "<code>".len()) else {
        return out;
    };
    let body = &html[code_start..html.rfind("</code>").unwrap_or(html.len())];

    for line in body.split(LINE).skip(1) {
        let mut rest = line;
        while let Some(at) = rest.find(SPAN) {
            // Text outside a span is a whitespace-only line.
            out.push_str(&unescape(&rest[..at]));
            let after = &rest[at + SPAN.len()..];
            let Some(name_end) = after.find(',') else { break };
            let Some(open_end) = after.find("\">") else { break };
            let Some(close) = after[open_end..].find("</span>") else { break };
            let name = after[..name_end].trim_start_matches("token-");
            let text = unescape(&after[open_end + 2..open_end + close]);
            if name == "foreground" {
                out.push_str(&text);
            } else {
                out.push('«');
                out.push_str(name);
                out.push('|');
                out.push_str(&text);
                out.push('»');
            }
            rest = &after[open_end + close + "</span>".len()..];
        }
        let tail = rest.find("</span>").map_or(rest, |end| &rest[..end]);
        out.push_str(&unescape(tail));
        out.push('\n');
    }
    // The final `<span class="line">` is the empty one that follows a
    // trailing newline, not a line of the source.
    if out.ends_with("\n\n") || out == "\n" {
        out.pop();
    }
    out
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}
