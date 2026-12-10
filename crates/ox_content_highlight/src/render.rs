//! Turns a tree-sitter highlight event stream into HTML.
//!
//! The markup is a `<pre class="ox-highlight
//! css-variables">` carrying the background and foreground colors, a `<code>`,
//! and one `<span class="line">` per line whose runs are `<span
//! style="color:var(...)">`. Downstream CSS, the code-annotation transforms and
//! the copy button all key off that shape.

use std::ops::Range;

use tree_sitter_highlight::HighlightEvent;

use crate::theme::{self, BACKGROUND, FOREGROUND, Token};

/// Writes `text` with the five HTML-significant bytes escaped.
fn push_escaped(out: &mut String, text: &str) {
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
}

/// Emits styled runs, splitting them across lines so every line stays a
/// self-contained `<span class="line">`.
///
/// Runs are coalesced as they arrive. Two neighbours with the same color
/// share one span, and whitespace joins whichever span is beside it, because
/// a space has no color to get wrong. A grammar reports `const`, ` `, `a`,
/// ` ` and `=` as five runs; three spans say the same thing in about half the
/// markup, and markup is most of what a highlighted page weighs.
pub struct Writer {
    out: String,
    open_line: bool,
    /// The token of the span currently open on this line, if one is.
    open_span: Option<Token>,
    /// Whitespace seen since the line began, waiting for a span to join.
    indent: String,
}

impl Writer {
    pub fn new(capacity: usize) -> Self {
        let mut out = String::with_capacity(capacity);
        out.push_str(
            "<pre class=\"ox-highlight css-variables\" style=\"background-color:var(--octc-syntax-",
        );
        out.push_str(BACKGROUND.name);
        out.push_str(", ");
        out.push_str(BACKGROUND.fallback);
        out.push_str(");");
        theme::push_color(&mut out, FOREGROUND);
        out.push_str("\" tabindex=\"0\"><code>");
        Self { out, open_line: false, open_span: None, indent: String::new() }
    }

    fn open_line(&mut self) {
        if !self.open_line {
            self.out.push_str("<span class=\"line\">");
            self.open_line = true;
        }
    }

    fn close_span(&mut self) {
        if self.open_span.take().is_some() {
            self.out.push_str("</span>");
        }
    }

    fn end_line(&mut self) {
        self.open_line();
        self.close_span();
        // A line of nothing but whitespace never met a span to join.
        if !self.indent.is_empty() {
            push_escaped(&mut self.out, &self.indent);
            self.indent.clear();
        }
        self.out.push_str("</span>\n");
        self.open_line = false;
    }

    /// Writes one piece of a single line under `token`.
    fn push_piece(&mut self, piece: &str, token: Token) {
        self.open_line();
        let blank = piece.bytes().all(|byte| byte == b' ' || byte == b'\t');
        if blank {
            if self.open_span.is_some() {
                push_escaped(&mut self.out, piece);
            } else {
                self.indent.push_str(piece);
            }
            return;
        }
        if self.open_span != Some(token) {
            self.close_span();
            self.out.push_str("<span style=\"");
            theme::push_color(&mut self.out, token);
            self.out.push_str("\">");
            self.open_span = Some(token);
            if !self.indent.is_empty() {
                push_escaped(&mut self.out, &self.indent);
                self.indent.clear();
            }
        }
        push_escaped(&mut self.out, piece);
    }

    /// Writes `text` under `token`, breaking runs at newlines.
    fn push_run(&mut self, text: &str, token: Option<Token>) {
        for (index, piece) in text.split('\n').enumerate() {
            if index > 0 {
                self.end_line();
            }
            if piece.is_empty() {
                continue;
            }
            self.push_piece(piece, token.unwrap_or(FOREGROUND));
        }
    }

    pub fn finish(mut self) -> String {
        // A trailing `<span class="line"></span>` is what the previous
        // highlighter emitted for the final newline, and the CSS line-number
        // counter is written against it.
        self.open_line();
        self.close_span();
        if !self.indent.is_empty() {
            push_escaped(&mut self.out, &self.indent);
        }
        self.out.push_str("</span></code></pre>");
        self.out
    }
}

/// Renders `code` with no tokenization, every line at the foreground color.
///
/// A `text` block has nothing to highlight, but it still has to come out in
/// the same `<pre>` the other blocks do — the copy button, line numbers and
/// annotation transforms all key off that markup. Handling it here rather than
/// declining it is also what lets a page of prose and plain-text snippets
/// avoid constructing the fallback highlighter at all.
pub fn render_plain(code: &str) -> String {
    let mut writer = Writer::new(code.len() * 2);
    writer.push_run(code, None);
    writer.finish()
}

/// Renders `code` given the events tree-sitter produced for it.
///
/// `capture_name` resolves a highlight index back to the capture name the
/// theme maps, which the caller holds because it owns the configuration.
pub fn render<'a, I, F>(code: &str, events: I, capture_name: F) -> Option<String>
where
    I: Iterator<Item = Result<HighlightEvent, tree_sitter_highlight::Error>>,
    F: Fn(usize) -> Option<&'a str>,
{
    let mut writer = Writer::new(code.len() * 4);
    render_into(&mut writer, code, 0..code.len(), events, capture_name)?;
    Some(writer.finish())
}

/// Writes the part of `code` inside `window` given the events tree-sitter
/// produced for all of `code`.
///
/// The window is how a caller highlights text it had to wrap first: MDX's
/// JSX is parsed inside a `<>…</>` it never shows, so only the bytes between
/// the wrapper's halves are written. Several calls into one writer stitch a
/// block together from regions highlighted by different grammars.
pub fn render_into<'a, I, F>(
    writer: &mut Writer,
    code: &str,
    window: Range<usize>,
    events: I,
    capture_name: F,
) -> Option<()>
where
    I: Iterator<Item = Result<HighlightEvent, tree_sitter_highlight::Error>>,
    F: Fn(usize) -> Option<&'a str>,
{
    let mut stack: Vec<Option<Token>> = Vec::new();
    // How many of the open highlights are comments. A comment is a comment to
    // its last character: where a grammar builds one out of tokens — Lua's
    // `--`, Rust's `//!`, Scala's `//` — the delimiter is a node of its own,
    // and the baseline that paints operators would otherwise color it as one.
    let mut comments = 0usize;

    for event in events {
        match event.ok()? {
            HighlightEvent::HighlightStart(highlight) => {
                let token = capture_name(highlight.0).and_then(theme::token_for);
                comments += usize::from(token == Some(theme::COMMENT));
                stack.push(token);
            }
            HighlightEvent::HighlightEnd => {
                if stack.pop() == Some(Some(theme::COMMENT)) {
                    comments = comments.saturating_sub(1);
                }
            }
            HighlightEvent::Source { start, end } => {
                let (start, end) = (start.max(window.start), end.min(window.end));
                if start >= end {
                    continue;
                }
                let text = code.get(start..end)?;
                let token = if comments > 0 {
                    Some(theme::COMMENT)
                } else {
                    stack.last().copied().flatten()
                };
                writer.push_run(text, token);
            }
        }
    }

    Some(())
}
