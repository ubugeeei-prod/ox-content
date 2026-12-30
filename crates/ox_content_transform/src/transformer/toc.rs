use rustc_hash::FxHashMap;

use ox_content_ast::{Document, Heading, Node};
use ox_content_renderer::slugify_heading;

use crate::TocEntry;

pub fn extract_toc(doc: &Document, max_depth: u8) -> Vec<TocEntry> {
    let mut entries = Vec::new();
    let mut slug_counts = FxHashMap::default();

    for node in &doc.children {
        let Node::Heading(heading) = node else {
            count_nested_headings(node, &mut slug_counts);
            continue;
        };
        let text = extract_heading_text(heading);
        let slug = heading_slug(heading, &text, &mut slug_counts);
        if heading.depth <= max_depth {
            push_nested_toc_entry(
                &mut entries,
                TocEntry { depth: heading.depth, text, slug, children: Vec::new() },
            );
        }
    }

    entries
}

/// Counts the slugs of headings inside containers. They get no entry, but the
/// renderer gives them ids, which moves the `-N` suffix of later duplicates.
fn count_nested_headings(node: &Node, counts: &mut FxHashMap<String, usize>) {
    let children = match node {
        Node::Heading(heading) => {
            heading_slug(heading, &extract_heading_text(heading), counts);
            return;
        }
        Node::List(list) => {
            for child in list.children.iter().flat_map(|item| &item.children) {
                count_nested_headings(child, counts);
            }
            return;
        }
        Node::BlockQuote(block_quote) => &block_quote.children,
        Node::ListItem(item) => &item.children,
        Node::FootnoteDefinition(definition) => &definition.children,
        Node::MdxJsxFlowElement(element) => &element.children,
        _ => return,
    };
    for child in children {
        count_nested_headings(child, counts);
    }
}

fn heading_slug(heading: &Heading, text: &str, counts: &mut FxHashMap<String, usize>) -> String {
    if let Some(id) = heading.id {
        reserve_slug(id, counts);
        id.to_string()
    } else {
        unique_slug(slugify_heading(text), counts)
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

fn reserve_slug(slug: &str, counts: &mut FxHashMap<String, usize>) {
    *counts.entry(slug.to_string()).or_insert(0) += 1;
}
