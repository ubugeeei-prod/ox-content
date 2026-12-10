//! MDX: Markdown whose blocks may also be ESM or JSX.
//!
//! No MDX grammar is published for tree-sitter, and neither neighbour reads
//! the whole format. As JavaScript, two adjacent elements — `<A />` on one
//! line, `<B />` on the next — are `(<A />) < B / …`, because automatic
//! semicolon insertion will not break before `<`. As HTML, an `import` line,
//! a `{expression}` and the Markdown itself all stay plain, which is most of
//! what an MDX example is there to show.
//!
//! MDX is block-structured, though: a block that opens with `import` or
//! `export` is ESM, one that opens with `<` or `{` is JSX, and anything else
//! is Markdown. So the block is cut along blank lines and each part goes to
//! the grammar that owns it. JSX is parsed wrapped in a fragment the reader
//! never sees, which turns adjacent elements into siblings — valid JSX that
//! parses the same way however many there are. A component whose Markdown
//! children follow a blank line leaves `<Callout>` and `</Callout>` in
//! blocks of their own, so each is completed with the invisible other half.
//! A part TSX still cannot parse stays Markdown.

use std::ops::Range;

use tree_sitter_highlight::{HighlightConfiguration, Highlighter};

use crate::languages::config_by_name;
use crate::render::{Writer, render_into};
use crate::theme::CAPTURE_NAMES;

/// Which grammar a part of the block belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Markdown,
    Esm,
    Jsx,
}

/// One part of the block: its grammar, its bytes, and for JSX the text it is
/// parsed between, which is never written.
#[derive(Debug, PartialEq, Eq)]
struct Part {
    kind: Kind,
    range: Range<usize>,
    wrap: Option<Wrap>,
}

/// Invisible text around a JSX part that makes it parse on its own.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Wrap {
    prefix: String,
    suffix: String,
}

impl Wrap {
    /// The ways to complete a JSX block, most likely first.
    ///
    /// A fragment makes adjacent elements siblings. A block holding only a
    /// component's opening tag needs its closing tag, and the closing tag's
    /// block needs the opening one, because the Markdown children between
    /// them belong to neither block.
    fn candidates(text: &str) -> Vec<Self> {
        let fragment = |prefix: &str, suffix: &str| Self {
            prefix: format!("<>{prefix}"),
            suffix: format!("{suffix}</>"),
        };
        let mut candidates = vec![fragment("", "")];
        let trimmed = text.trim_start_matches(' ');
        if let Some(rest) = trimmed.strip_prefix("</") {
            let name = tag_name(rest);
            if !name.is_empty() {
                candidates.push(fragment(&format!("<{name}>"), ""));
            }
        } else if let Some(rest) = trimmed.strip_prefix('<') {
            let name = tag_name(rest);
            if !name.is_empty() {
                candidates.push(fragment("", &format!("</{name}>")));
            }
        }
        candidates
    }

    fn apply(&self, out: &mut String, text: &str) {
        out.clear();
        out.push_str(&self.prefix);
        out.push_str(text);
        out.push_str(&self.suffix);
    }
}

/// The element name at the start of `rest`, member and namespace parts
/// included.
fn tag_name(rest: &str) -> &str {
    let end = rest
        .find(|ch: char| !(ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.' | ':' | '$')))
        .unwrap_or(rest.len());
    &rest[..end]
}

/// Highlights `code` as MDX, returning the full `<pre>` block.
pub fn highlight(code: &str) -> Option<String> {
    let markdown = config_by_name("markdown")?;
    let tsx = config_by_name("tsx")?;
    let mut highlighter = Highlighter::new();
    let mut writer = Writer::new(code.len() * 4);
    let mut wrapped = String::new();

    for part in segments(code, &mut |kind, text| accept(tsx, kind, text)) {
        let text = &code[part.range];
        let config = if part.kind == Kind::Markdown { markdown } else { tsx };
        match part.wrap {
            None => write(&mut highlighter, &mut writer, config, text, 0..text.len())?,
            Some(wrap) => {
                wrap.apply(&mut wrapped, text);
                let window = wrap.prefix.len()..wrap.prefix.len() + text.len();
                write(&mut highlighter, &mut writer, config, &wrapped, window)?;
            }
        }
    }
    Some(writer.finish())
}

fn write(
    highlighter: &mut Highlighter,
    writer: &mut Writer,
    config: &'static HighlightConfiguration,
    source: &str,
    window: Range<usize>,
) -> Option<()> {
    // The closure is not redundant: see `highlight_to_html`.
    #[allow(clippy::redundant_closure)]
    let events =
        highlighter.highlight(config, source.as_bytes(), None, |name| config_by_name(name)).ok()?;
    render_into(writer, source, window, events, |index| CAPTURE_NAMES.get(index).copied())
}

/// How `text` reads as `kind` without a syntax error, if it can.
///
/// `None` rejects the block; `Some(None)` takes it as it stands, and
/// `Some(Some(wrap))` takes it parsed inside `wrap`.
#[allow(clippy::option_option)]
fn accept(tsx: &HighlightConfiguration, kind: Kind, text: &str) -> Option<Option<Wrap>> {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&tsx.language).ok()?;
    let mut parses =
        |source: &str| parser.parse(source, None).is_some_and(|tree| !tree.root_node().has_error());
    if kind != Kind::Jsx {
        return parses(text).then_some(None);
    }
    let mut wrapped = String::new();
    Wrap::candidates(text)
        .into_iter()
        .find(|wrap| {
            wrap.apply(&mut wrapped, text);
            parses(&wrapped)
        })
        .map(Some)
}

/// Cuts `code` into consecutive parts, each one grammar's.
///
/// `accept` confirms that a block which opens like ESM or JSX really is one,
/// as [`accept`] does; a block it rejects is Markdown. Fenced code is Markdown
/// to its closing fence, blank lines included, so an `import` inside a fence
/// stays code.
#[allow(clippy::option_option)]
fn segments(code: &str, accept: &mut dyn FnMut(Kind, &str) -> Option<Option<Wrap>>) -> Vec<Part> {
    let lines = lines(code);
    let mut parts: Vec<Part> = Vec::new();
    let mut push = |kind: Kind, range: Range<usize>, wrap: Option<Wrap>| match parts.last_mut() {
        Some(last)
            if kind == Kind::Markdown
                && last.kind == Kind::Markdown
                && last.range.end == range.start =>
        {
            last.range.end = range.end;
        }
        _ => parts.push(Part { kind, range, wrap }),
    };

    let mut fence: Option<Fence> = None;
    let mut block_start = true;
    let mut index = 0;
    while index < lines.len() {
        let line = &code[lines[index].clone()];
        if let Some(open) = fence {
            if open.closed_by(line) {
                fence = None;
            }
            push(Kind::Markdown, lines[index].clone(), None);
            index += 1;
            continue;
        }
        if is_blank(line) {
            block_start = true;
            push(Kind::Markdown, lines[index].clone(), None);
            index += 1;
            continue;
        }
        if block_start {
            block_start = false;
            let kind = classify(line);
            if kind != Kind::Markdown {
                let end = lines[index..]
                    .iter()
                    .position(|range| is_blank(&code[range.clone()]))
                    .map_or(lines.len(), |offset| index + offset);
                let range = lines[index].start..lines[end - 1].end;
                if let Some(wrap) = accept(kind, &code[range.clone()]) {
                    push(kind, range, wrap);
                    index = end;
                    continue;
                }
            }
        }
        fence = Fence::opened_by(line);
        push(Kind::Markdown, lines[index].clone(), None);
        index += 1;
    }
    parts
}

/// Each line's byte range, its newline included.
fn lines(code: &str) -> Vec<Range<usize>> {
    let mut lines = Vec::new();
    let mut start = 0;
    for (at, _) in code.match_indices('\n') {
        lines.push(start..at + 1);
        start = at + 1;
    }
    if start < code.len() {
        lines.push(start..code.len());
    }
    lines
}

fn is_blank(line: &str) -> bool {
    line.bytes().all(|byte| byte.is_ascii_whitespace())
}

/// What the first line of a block says the block is.
fn classify(line: &str) -> Kind {
    // ESM has to start its line; Markdown allows up to three spaces before a
    // block, and MDX reads JSX after them too.
    let starts_esm = ["import", "export"].iter().any(|keyword| {
        line.strip_prefix(keyword)
            .and_then(|rest| rest.bytes().next())
            .is_some_and(|next| matches!(next, b' ' | b'\t' | b'{' | b'*'))
    });
    if starts_esm {
        return Kind::Esm;
    }
    let indent = line.bytes().take_while(|&byte| byte == b' ').count();
    if indent > 3 {
        return Kind::Markdown;
    }
    let rest = &line.as_bytes()[indent..];
    match rest {
        [b'{', ..] => Kind::Jsx,
        [b'<', next, ..] if next.is_ascii_alphabetic() || matches!(next, b'>' | b'/') => Kind::Jsx,
        _ => Kind::Markdown,
    }
}

/// An open fenced code block: its fence character and length.
#[derive(Clone, Copy)]
struct Fence {
    byte: u8,
    len: usize,
}

impl Fence {
    fn opened_by(line: &str) -> Option<Self> {
        let rest = line.trim_start_matches(' ');
        if line.len() - rest.len() > 3 {
            return None;
        }
        let byte = *rest.as_bytes().first()?;
        if byte != b'`' && byte != b'~' {
            return None;
        }
        let len = rest.bytes().take_while(|&next| next == byte).count();
        // A backtick fence's info string may not contain a backtick.
        let info_ok = byte == b'~' || !rest[len..].contains('`');
        (len >= 3 && info_ok).then_some(Self { byte, len })
    }

    fn closed_by(self, line: &str) -> bool {
        let rest = line.trim_start_matches(' ');
        if line.len() - rest.len() > 3 {
            return false;
        }
        let len = rest.bytes().take_while(|&next| next == self.byte).count();
        len >= self.len && is_blank(&rest[len..])
    }
}

#[cfg(test)]
mod tests;
