//! A browser-free Markdown view backed by GPUI's variable-height virtual list.
use std::rc::Rc;

use gpui::{
    AnyElement, Context, FontWeight, ListAlignment, ListState, SharedString, StyledText, Window,
    div, list, prelude::*, px, rgb,
};
use ox_content_allocator::Allocator;
use ox_content_ast::Node;
use ox_content_parser::{ParseError, Parser, ParserOptions};

mod inline;
#[cfg(any(target_os = "ios", target_os = "android"))]
pub mod mobile;
use inline::Line;

pub use gpui;
#[cfg(any(target_os = "ios", target_os = "android"))]
pub use gpui_mobile;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Body,
    Heading(u8),
    Code,
    Rule,
}

#[derive(PartialEq)]
struct Block {
    kind: Kind,
    indent: usize,
    quote: bool,
    text: SharedString,
    marks: Vec<inline::Mark>,
}

impl Block {
    fn element(&self) -> AnyElement {
        let row = div().w_full().px_3().py_1().pl(px(12. + 16. * self.indent as f32));
        let row = if self.quote { row.border_l_2().border_color(rgb(0x94a3b8)) } else { row };
        let row = match self.kind {
            Kind::Heading(level) => {
                row.font_weight(FontWeight::BOLD).text_size(px(32. - 3. * f32::from(level))).pt_3()
            }
            Kind::Code => row.font_family("monospace").bg(rgb(0xeff3f8)).rounded_md(),
            Kind::Rule => return row.border_b_1().border_color(rgb(0x94a3b8)).into_any_element(),
            Kind::Body => row,
        };
        row.child(StyledText::new(self.text.clone()).with_highlights(self.marks.iter().cloned()))
            .into_any_element()
    }
}

/// Parse on a worker thread, then install the owned blocks on the UI thread.
pub struct Markdown(Vec<Block>);

impl Markdown {
    pub fn parse(source: &str) -> Result<Self, ParseError> {
        let arena = Allocator::for_source_len(source.len());
        let doc = Parser::with_options(&arena, source, ParserOptions::gfm()).parse()?;
        let mut blocks = Self(Vec::with_capacity(doc.children.len()));
        blocks.collect(&doc.children, 0, false, String::new());
        Ok(blocks)
    }

    pub fn block_count(&self) -> usize {
        self.0.len()
    }

    fn collect(&mut self, nodes: &[Node<'_>], indent: usize, quote: bool, mut prefix: String) {
        for node in nodes {
            let mut line = Line::default();
            let mut kind = Kind::Body;
            match node {
                Node::BlockQuote(q) => {
                    self.collect(&q.children, indent + 1, true, std::mem::take(&mut prefix));
                    continue;
                }
                Node::List(l) => {
                    for (i, item) in l.children.iter().enumerate() {
                        let marker = match item.checked {
                            Some(true) => "☑ ".to_owned(),
                            Some(false) => "☐ ".to_owned(),
                            None if l.ordered => format!("{}. ", l.start.unwrap_or(1) as usize + i),
                            None => "• ".to_owned(),
                        };
                        self.collect(&item.children, indent + 1, quote, marker);
                    }
                    continue;
                }
                Node::Paragraph(p) => line.inlines(&p.children, Default::default()),
                Node::Heading(h) => {
                    kind = Kind::Heading(h.depth);
                    line.inlines(&h.children, Default::default());
                }
                Node::CodeBlock(code) => {
                    // Bound shaping and layout work even for very long code fences.
                    for text in code.value.lines() {
                        self.0.push(Block {
                            kind: Kind::Code,
                            indent,
                            quote,
                            text: if text.is_empty() { " " } else { text }.to_owned().into(),
                            marks: Vec::new(),
                        });
                    }
                    continue;
                }
                Node::Table(table) => {
                    for row in &table.children {
                        let mut cells = Line::default();
                        for (i, cell) in row.children.iter().enumerate() {
                            if i != 0 {
                                cells.text.push_str("  │  ");
                            }
                            cells.inlines(&cell.children, Default::default());
                        }
                        self.0.push(cells.finish(Kind::Body, indent, quote));
                    }
                    continue;
                }
                Node::ThematicBreak(_) => kind = Kind::Rule,
                Node::FootnoteDefinition(f) => {
                    self.collect(&f.children, indent, quote, format!("[{}] ", f.identifier));
                    continue;
                }
                // Raw HTML, link definitions and executable MDX are never evaluated.
                _ => continue,
            }
            if !prefix.is_empty() {
                for (range, _) in &mut line.marks {
                    range.start += prefix.len();
                    range.end += prefix.len();
                }
                line.text.insert_str(0, &prefix);
                prefix.clear();
            }
            self.0.push(line.finish(kind, indent, quote));
        }
    }
}

pub struct MarkdownView {
    blocks: Rc<Markdown>,
    state: ListState,
}

impl MarkdownView {
    pub fn new(document: Markdown) -> Self {
        let state = ListState::new(document.block_count(), ListAlignment::Top, px(240.));
        Self { blocks: Rc::new(document), state }
    }

    /// Preserve cached row heights and scroll position outside the changed range.
    pub fn update(&mut self, document: Markdown, cx: &mut Context<Self>) {
        let old = &self.blocks.0;
        let new = &document.0;
        let start = old.iter().zip(new).take_while(|(a, b)| a == b).count();
        let tail = old[start..]
            .iter()
            .rev()
            .zip(new[start..].iter().rev())
            .take_while(|(a, b)| a == b)
            .count();
        if start + tail == old.len() && old.len() == new.len() {
            return;
        }
        self.state.splice(start..old.len() - tail, new.len() - start - tail);
        self.blocks = Rc::new(document);
        cx.notify();
    }
}

impl Render for MarkdownView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let document = self.blocks.clone();
        div()
            .size_full()
            .bg(rgb(0xffffff))
            .text_color(rgb(0x182235))
            .child(list(self.state.clone(), move |i, _, _| document.0[i].element()).size_full())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owned_rows_preserve_utf8_and_nested_styles() {
        fn send<T: Send>() {}
        send::<Markdown>();
        let doc = Markdown::parse("# 文\n\n- [x] **太字**\n\n> hello\n\n```\na\nb\n```").unwrap();
        assert_eq!(doc.block_count(), 5);
        assert_eq!(doc.0[0].kind, Kind::Heading(1));
        let item = &doc.0[1];
        assert_eq!(&item.text[item.marks[0].0.clone()], "太字");
        assert!(doc.0[2].quote);
        assert_eq!(doc.0[4].kind, Kind::Code);
    }
}
