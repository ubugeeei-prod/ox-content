use super::{Block, Kind};
use gpui::{FontStyle, FontWeight, HighlightStyle, rgb};
use ox_content_ast::Node;

pub(super) type Mark = (std::ops::Range<usize>, HighlightStyle);

#[derive(Default)]
pub(super) struct Line {
    pub text: String,
    pub marks: Vec<Mark>,
}

impl Line {
    pub fn finish(self, kind: Kind, indent: usize, quote: bool) -> Block {
        Block { kind, indent, quote, text: self.text.into(), marks: self.marks }
    }

    // Emit only leaf ranges so nested marks never overlap in StyledText.
    pub fn inlines(&mut self, nodes: &[Node<'_>], parent: HighlightStyle) {
        for node in nodes {
            let start = self.text.len();
            let mut style = parent;
            match node {
                Node::Text(t) => self.text.push_str(t.value),
                Node::Image(i) => self.text.push_str(i.alt),
                Node::Break(_) => self.text.push('\n'),
                Node::InlineCode(c) => {
                    style.background_color = Some(rgb(0xe5ecf5).into());
                    self.text.push_str(c.value);
                }
                Node::FootnoteReference(f) => {
                    self.text.push('[');
                    self.text.push_str(f.identifier);
                    self.text.push(']');
                }
                _ => {
                    let children = match node {
                        Node::Strong(s) => {
                            style.font_weight = Some(FontWeight::BOLD);
                            &s.children
                        }
                        Node::Emphasis(e) => {
                            style.font_style = Some(FontStyle::Italic);
                            &e.children
                        }
                        Node::Link(l) => {
                            style.color = Some(rgb(0x1859b7).into());
                            style.underline = Some(Default::default());
                            &l.children
                        }
                        Node::Delete(d) => {
                            style.strikethrough = Some(Default::default());
                            &d.children
                        }
                        _ => continue,
                    };
                    self.inlines(children, style);
                    continue;
                }
            }
            if start < self.text.len() && style != HighlightStyle::default() {
                self.marks.push((start..self.text.len(), style));
            }
        }
    }
}
