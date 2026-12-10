mod blocks;
mod links;
mod scan;
mod tag;
#[cfg(test)]
mod tests;
mod text;

pub use blocks::{
    HighlightedDocument, PendingBlock, apply_pending_highlights, highlight_code_blocks,
};

use scan::{collect_pre_blocks, find_next_start_tag, find_next_tag_bounds};
use tag::ParsedAttribute;

#[derive(Debug, Clone, PartialEq, Eq)]
struct LineMetadata {
    class_names: Vec<String>,
    id: Option<String>,
    data_attributes: Vec<ParsedAttribute>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CodeBlockMetadata {
    pre_classes: Vec<String>,
    pre_data_attributes: Vec<ParsedAttribute>,
    code_classes: Vec<String>,
    code_data_attributes: Vec<ParsedAttribute>,
    language: Option<String>,
    lines: Vec<LineMetadata>,
}

fn extract_code_block_metadata(original_block: &str) -> CodeBlockMetadata {
    let mut index = 0;
    let mut pre_classes = Vec::new();
    let mut pre_data_attributes = Vec::new();
    let mut code_classes = Vec::new();
    let mut code_data_attributes = Vec::new();
    let mut language = None;
    let mut lines = Vec::new();

    while let Some(bounds) = find_next_tag_bounds(original_block, index) {
        index = bounds.end;
        if !matches!(bounds.name(original_block), "pre" | "code" | "span") {
            continue;
        }
        let Some(tag) = bounds.parse(original_block) else {
            continue;
        };
        match tag.name.as_str() {
            "pre" if pre_classes.is_empty() => {
                pre_classes = tag.class_names();
                pre_data_attributes = tag.data_attributes();
            }
            "code" if code_classes.is_empty() => {
                code_classes = tag.class_names();
                code_data_attributes = tag.data_attributes();
                language = code_classes
                    .iter()
                    .find_map(|class_name| class_name.strip_prefix("language-"))
                    .map(ToString::to_string);
            }
            "span" => {
                let class_names = tag.class_names();
                if class_names.iter().any(|class_name| class_name == "line") {
                    lines.push(LineMetadata {
                        class_names,
                        id: tag.attribute_value("id").map(ToString::to_string),
                        data_attributes: tag.data_attributes(),
                    });
                }
            }
            _ => {}
        }
    }

    CodeBlockMetadata {
        pre_classes,
        pre_data_attributes,
        code_classes,
        code_data_attributes,
        language,
        lines,
    }
}

/// Splices `highlighted_block` in for `original_block`, keeping the original's
/// classes, data attributes and per-line metadata.
///
/// `language` names the language the block was highlighted as, for callers
/// that resolved a default the original markup does not carry. `None` keeps
/// whatever `data-language` the highlighter itself emitted.
fn merge_highlighted_code_block(
    original_block: &str,
    highlighted_block: &str,
    language: Option<&str>,
) -> String {
    let metadata = extract_code_block_metadata(original_block);
    // The wrapper advertises the language the block was highlighted as, which
    // for a bare fence is the caller's default. The inner `<code>` only ever
    // advertises a language the original markup actually named, so a bare
    // fence leaves it off exactly as the rehype pass did.
    let pre_language = language.or(metadata.language.as_deref());
    let code_language = metadata.language.as_deref();
    let mut merged = String::with_capacity(highlighted_block.len() + 64);
    let mut index = 0;
    let mut pre_updated = false;
    let mut code_updated = false;
    let mut line_index = 0;

    while let Some(bounds) = find_next_tag_bounds(highlighted_block, index) {
        merged.push_str(&highlighted_block[index..bounds.start]);
        index = bounds.end;
        let raw = bounds.raw(highlighted_block);

        // Only the wrapper and the line spans take the original's metadata.
        // Everything else — the color runs, which are most of a block — is
        // copied as it stands, so it is never parsed. A span without the text
        // `class` anywhere in it cannot have a class attribute.
        let wanted = match bounds.name(highlighted_block) {
            "pre" => !pre_updated,
            "code" => !code_updated,
            "span" => mentions_class(raw),
            _ => false,
        };
        let Some(mut tag) = wanted.then(|| bounds.parse(highlighted_block)).flatten() else {
            merged.push_str(raw);
            continue;
        };
        match tag.name.as_str() {
            "pre" => {
                tag.merge_class_names(&metadata.pre_classes);
                tag.merge_data_attributes(&metadata.pre_data_attributes);
                if let Some(language) = pre_language {
                    tag.set_attribute("data-language", language);
                }
                merged.push_str(&tag.to_html());
                pre_updated = true;
            }
            "code" => {
                if !metadata.code_classes.is_empty() {
                    tag.set_class_names(&metadata.code_classes);
                }
                tag.merge_data_attributes(&metadata.code_data_attributes);
                if let Some(language) = code_language {
                    tag.set_attribute("data-language", language);
                }
                merged.push_str(&tag.to_html());
                code_updated = true;
            }
            _ => {
                let is_line = tag.class_names().iter().any(|class_name| class_name == "line");
                if is_line {
                    if let Some(line_metadata) = metadata.lines.get(line_index) {
                        tag.merge_class_names(&line_metadata.class_names);
                        if let Some(id) = line_metadata.id.as_deref() {
                            tag.set_attribute("id", id);
                        }
                        tag.merge_data_attributes(&line_metadata.data_attributes);
                    }
                    line_index += 1;
                    merged.push_str(&tag.to_html());
                } else {
                    merged.push_str(raw);
                }
            }
        }
    }

    merged.push_str(&highlighted_block[index..]);
    merged
}

/// Whether `raw` contains `class` anywhere, which a tag with a class
/// attribute must.
///
/// Asked of every color span in a block, so it looks for the `c`s with
/// `memchr` rather than building a substring searcher each time.
fn mentions_class(raw: &str) -> bool {
    let bytes = raw.as_bytes();
    memchr::memchr_iter(b'c', bytes).any(|at| bytes[at..].starts_with(b"class"))
}

/// The class list and inner markup of the `<code>` inside a highlighted block.
struct HighlightedCode<'a> {
    classes: Vec<String>,
    inner: &'a str,
}

fn find_highlighted_code(block: &str) -> Option<HighlightedCode<'_>> {
    let mut index = 0;

    while let Some(tag_match) = find_next_start_tag(block, index) {
        if tag_match.tag.name == "code" {
            let inner_end = block.rfind("</code>")?;
            if inner_end < tag_match.end {
                return None;
            }
            return Some(HighlightedCode {
                classes: tag_match.tag.class_names(),
                inner: &block[tag_match.end..inner_end],
            });
        }
        index = tag_match.end;
    }

    None
}

/// Rewrites a standalone `<code>` element around a highlighted body.
///
/// `highlighted_block` is a whole `<pre><code>…</code></pre>` from the
/// highlighter, of which only the inner markup of its `<code>` is kept: the
/// element being replaced is inline, so it must not gain a block wrapper. The
/// original element keeps its own attributes and class order, with the
/// highlighter's classes and the `ox-highlight-inline` marker merged in after
/// them, which is the same shape the rehype pass produced.
fn merge_highlighted_inline_code(original_code: &str, highlighted_block: &str) -> Option<String> {
    let highlighted = find_highlighted_code(highlighted_block)?;
    let mut tag = find_next_start_tag(original_code, 0)?.tag;

    tag.merge_class_names(&highlighted.classes);
    tag.merge_class_names(std::slice::from_ref(&String::from("ox-highlight-inline")));

    let language = tag
        .class_names()
        .iter()
        .find_map(|class_name| class_name.strip_prefix("language-"))
        .map(ToString::to_string);
    if let Some(language) = language {
        tag.set_attribute("data-language", &language);
    }

    let inner = links::reapply_links(original_code, highlighted.inner);
    let mut merged = String::with_capacity(inner.len() + 128);
    merged.push_str(&tag.to_html());
    merged.push_str(&inner);
    merged.push_str("</code>");
    Some(merged)
}

pub fn merge_highlighted_code_blocks(original_html: &str, highlighted_html: &str) -> String {
    let original_blocks = collect_pre_blocks(original_html);
    let highlighted_blocks = collect_pre_blocks(highlighted_html);

    if highlighted_blocks.is_empty() {
        return highlighted_html.to_string();
    }

    let mut merged = String::with_capacity(highlighted_html.len() + 128);
    let mut cursor = 0;

    for (index, (highlight_start, highlight_end)) in highlighted_blocks.iter().enumerate() {
        merged.push_str(&highlighted_html[cursor..*highlight_start]);

        if let Some((original_start, original_end)) = original_blocks.get(index) {
            merged.push_str(&merge_highlighted_code_block(
                &original_html[*original_start..*original_end],
                &highlighted_html[*highlight_start..*highlight_end],
                None,
            ));
        } else {
            merged.push_str(&highlighted_html[*highlight_start..*highlight_end]);
        }

        cursor = *highlight_end;
    }

    merged.push_str(&highlighted_html[cursor..]);
    merged
}
