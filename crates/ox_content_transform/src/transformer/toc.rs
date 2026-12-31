use rustc_hash::{FxHashMap, FxHashSet};

use ox_content_ast::{Document, Heading, Node};
use ox_content_renderer::slugify_heading;

use crate::TocEntry;

/// Lists the headings of the document. `semantic_footnotes` has to match the
/// renderer option, because it decides which footnotes are rendered.
pub fn extract_toc(doc: &Document, max_depth: u8, semantic_footnotes: bool) -> Vec<TocEntry> {
    let mut entries = Vec::new();
    let mut slugs = SlugCounter { semantic_footnotes, ..SlugCounter::default() };

    for node in &doc.children {
        let Node::Heading(heading) = node else {
            slugs.count_nested(node);
            continue;
        };
        let text = extract_heading_text(heading);
        let slug = slugs.heading_slug(heading, &text);
        if heading.depth <= max_depth {
            push_nested_toc_entry(
                &mut entries,
                TocEntry { depth: heading.depth, text, slug, children: Vec::new() },
            );
        }
    }

    entries
}

/// Gives headings the same slugs as the ids that the renderer writes.
#[derive(Default)]
struct SlugCounter<'a> {
    counts: FxHashMap<String, usize>,
    semantic_footnotes: bool,
    rendered_footnotes: FxHashSet<&'a str>,
}

impl<'a> SlugCounter<'a> {
    /// Counts the slugs of headings inside containers. They get no entry, but the
    /// renderer gives them ids, which moves the `-N` suffix of later duplicates.
    fn count_nested(&mut self, node: &Node<'a>) {
        let children = match node {
            Node::Heading(heading) => {
                self.heading_slug(heading, &extract_heading_text(heading));
                return;
            }
            Node::List(list) => {
                for child in list.children.iter().flat_map(|item| &item.children) {
                    self.count_nested(child);
                }
                return;
            }
            Node::FootnoteDefinition(definition) => {
                // Semantic footnotes render only the first definition of an identifier.
                if self.semantic_footnotes
                    && self.rendered_footnotes.contains(definition.identifier)
                {
                    return;
                }
                for child in &definition.children {
                    self.count_nested(child);
                }
                self.rendered_footnotes.insert(definition.identifier);
                return;
            }
            Node::BlockQuote(block_quote) => &block_quote.children,
            Node::ListItem(item) => &item.children,
            Node::DefinitionList(list) => &list.children,
            Node::DefinitionListDefinition(definition) => &definition.children,
            Node::MdxJsxFlowElement(element) => &element.children,
            _ => return,
        };
        for child in children {
            self.count_nested(child);
        }
    }

    fn heading_slug(&mut self, heading: &Heading, text: &str) -> String {
        if let Some(id) = heading.id {
            *self.counts.entry(id.to_string()).or_insert(0) += 1;
            id.to_string()
        } else {
            unique_slug(slugify_heading(text), &mut self.counts)
        }
    }
}

fn push_nested_toc_entry(entries: &mut Vec<TocEntry>, entry: TocEntry) {
    if let Some(last) = entries.last_mut()
        && last.depth < entry.depth
    {
        push_nested_toc_entry(&mut last.children, entry);
        return;
    }

    entries.push(entry);
}

fn extract_heading_text(heading: &Heading) -> String {
    let mut text = String::new();
    for child in &heading.children {
        collect_text(child, &mut text);
    }
    text
}

fn collect_text(node: &Node, text: &mut String) {
    match node {
        Node::Text(t) => text.push_str(t.value),
        Node::Emphasis(e) => {
            for child in &e.children {
                collect_text(child, text);
            }
        }
        Node::Strong(s) => {
            for child in &s.children {
                collect_text(child, text);
            }
        }
        Node::InlineCode(c) => text.push_str(c.value),
        Node::Delete(d) => {
            for child in &d.children {
                collect_text(child, text);
            }
        }
        Node::Superscript(s) => {
            for child in &s.children {
                collect_text(child, text);
            }
        }
        Node::Subscript(s) => {
            for child in &s.children {
                collect_text(child, text);
            }
        }
        Node::Link(l) => {
            for child in &l.children {
                collect_text(child, text);
            }
        }
        _ => {}
    }
}

fn unique_slug(slug: String, counts: &mut FxHashMap<String, usize>) -> String {
    let slug = if slug.is_empty() { "section".to_string() } else { slug };
    let count = counts.entry(slug.clone()).or_insert(0);
    let unique = if *count == 0 { slug } else { format!("{slug}-{count}") };
    *count += 1;
    unique
}
