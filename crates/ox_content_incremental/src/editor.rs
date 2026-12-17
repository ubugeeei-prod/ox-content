use std::ops::Range;

use ox_content_allocator::Allocator;
use ox_content_ast::Node;
use ox_content_parser::{ParseError, Parser, ParserOptions};
use ox_content_renderer::{HtmlRenderer, HtmlRendererOptions};

/// A replacement in the previous HTML, in UTF-8 bytes.
#[derive(Debug)]
pub struct HtmlPatch<'a> {
    pub range: Range<usize>,
    pub replacement: &'a str,
}

#[derive(Debug)]
pub enum EditError {
    InvalidRange,
    Parse(ParseError),
}

impl std::fmt::Display for EditError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidRange => f.write_str("invalid UTF-8 byte range"),
            Self::Parse(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for EditError {}

struct Paragraph {
    source: Range<usize>,
    html: Range<usize>,
}

/// Editable Markdown snapshot. Isolated paragraph edits reparse only that
/// paragraph. Structural edits rebuild document-wide state before committing.
pub struct EditableMarkdown {
    source: String,
    html: String,
    options: ParserOptions,
    paragraphs: Vec<Paragraph>,
    render_options: HtmlRendererOptions,
}

impl EditableMarkdown {
    pub fn new(source: String, options: ParserOptions) -> Result<Self, ParseError> {
        Self::with_options(source, options, HtmlRendererOptions::default())
    }

    pub fn with_options(
        source: String,
        options: ParserOptions,
        render_options: HtmlRendererOptions,
    ) -> Result<Self, ParseError> {
        let arena = Allocator::for_source_len(source.len());
        let doc = Parser::with_options(&arena, &source, options.clone()).parse()?;
        let mut paragraphs = Vec::new();
        let mut nodes = doc.children.iter();
        let html =
            HtmlRenderer::with_options(render_options.clone()).render_with_ranges(&doc, |html| {
                if let Some(Node::Paragraph(p)) = nodes.next() {
                    let start = p.span.start as usize;
                    let end = p.span.end as usize;
                    let text = &source[start..end];
                    let body = text.trim_end_matches(['\r', '\n']);
                    // A blank line on each side prevents lazy continuations.
                    if (start == 0 || source[..start].ends_with("\n\n"))
                        && (end == source.len() || source[end..].starts_with('\n'))
                        && independent(body)
                    {
                        paragraphs.push(Paragraph { source: start..start + body.len(), html });
                    }
                }
            });
        Ok(Self { source, html, options, paragraphs, render_options })
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn html(&self) -> &str {
        &self.html
    }

    /// Invalid ranges and parser errors leave the snapshot untouched.
    pub fn replace(&mut self, range: Range<usize>, text: &str) -> Result<HtmlPatch<'_>, EditError> {
        let old = self.source.get(range.clone()).ok_or(EditError::InvalidRange)?;
        if old == text {
            return Ok(HtmlPatch { range: 0..0, replacement: "" });
        }
        let index = self.paragraphs.partition_point(|p| p.source.end < range.start);
        if let Some(p) = self.paragraphs.get(index)
            && p.source.start <= range.start
            && range.end <= p.source.end
        {
            let start = p.source.start;
            let mut body = self.source[p.source.clone()].to_owned();
            body.replace_range(range.start - start..range.end - start, text);
            if independent(&body) {
                let arena = Allocator::for_source_len(body.len());
                let doc = Parser::with_options(&arena, &body, self.options.clone())
                    .parse()
                    .map_err(EditError::Parse)?;
                if matches!(&doc.children[..], [Node::Paragraph(_)]) {
                    let rendered =
                        HtmlRenderer::with_options(self.render_options.clone()).render(&doc);
                    let html_range = p.html.clone();
                    let source_delta = body.len().cast_signed() - p.source.len().cast_signed();
                    let html_delta = rendered.len().cast_signed() - html_range.len().cast_signed();
                    self.source.replace_range(range, text);
                    self.html.replace_range(html_range.clone(), &rendered);
                    let new_end = html_range.start + rendered.len();
                    self.paragraphs[index].source.end = start + body.len();
                    self.paragraphs[index].html.end = new_end;
                    for later in &mut self.paragraphs[index + 1..] {
                        shift(&mut later.source, source_delta);
                        shift(&mut later.html, html_delta);
                    }
                    return Ok(HtmlPatch {
                        replacement: &self.html[html_range.start..new_end],
                        range: html_range,
                    });
                }
            }
        }

        let mut source = self.source.clone();
        source.replace_range(range, text);
        let next = Self::with_options(source, self.options.clone(), self.render_options.clone())
            .map_err(EditError::Parse)?;
        let range = 0..self.html.len();
        *self = next;
        Ok(HtmlPatch { range, replacement: &self.html })
    }
}

fn shift(range: &mut Range<usize>, delta: isize) {
    range.start = range.start.saturating_add_signed(delta);
    range.end = range.end.saturating_add_signed(delta);
}

// Exclude global references, inline TOCs, raw HTML, multi-line constructs
// and indentation that could attach this block to an earlier list.
fn independent(text: &str) -> bool {
    text.starts_with(char::is_alphanumeric) && !text.contains(['[', '<', '\r', '\n'])
}
