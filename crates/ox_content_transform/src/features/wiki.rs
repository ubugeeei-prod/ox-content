use ox_content_allocator::Allocator;
use ox_content_parser::{Parser, ParserOptions};
use rustc_hash::FxHashMap;

use super::ResolvedWikiLinkOptions;

#[derive(Default)]
pub(super) struct LocalHeadings {
    ids: rustc_hash::FxHashSet<String>,
    by_text: FxHashMap<String, String>,
}

impl LocalHeadings {
    pub(super) fn collect(source: &str, options: &ParserOptions, semantic_footnotes: bool) -> Self {
        let allocator = Allocator::new();
        let mut headings = Self::default();
        if let Ok(doc) = Parser::with_options(&allocator, source, options.clone()).parse() {
            headings.add(crate::transformer::extract_toc(&doc, 6, semantic_footnotes));
        }
        headings
    }

    fn add(&mut self, entries: Vec<crate::TocEntry>) {
        for entry in entries {
            self.ids.insert(entry.slug.clone());
            self.by_text.entry(entry.text).or_insert(entry.slug);
            self.add(entry.children);
        }
    }
}

pub(super) fn replace_wiki_links<'a>(
    segment: &str,
    options: &ResolvedWikiLinkOptions,
    headings: impl Fn() -> &'a LocalHeadings,
    out: &mut String,
) {
    let bytes = segment.as_bytes();
    let mut cursor = 0usize;
    while let Some(relative) = segment[cursor..].find("[[") {
        let start = cursor + relative;
        // `\[[Page]]` asks for the brackets as text. Rewriting it left the
        // backslash in front of a generated link, which then showed as text.
        if is_backslash_escaped(bytes, start) {
            out.push_str(&segment[cursor..=start]);
            cursor = start + 1;
            continue;
        }
        let embed =
            start > 0 && bytes[start - 1] == b'!' && !is_backslash_escaped(bytes, start - 1);
        let literal_start = if embed { start - 1 } else { start };
        out.push_str(&segment[cursor..literal_start]);
        let inner_start = start + 2;
        let Some(close_relative) = segment[inner_start..].find("]]") else {
            out.push_str(&segment[literal_start..]);
            return;
        };
        let close = inner_start + close_relative;
        let inner = segment[inner_start..close].trim();
        if inner.is_empty() {
            out.push_str(&segment[literal_start..close + 2]);
            cursor = close + 2;
            continue;
        }

        // `[[toc]]` is the renderer's in-body outline directive, not a page
        // reference. Rewriting it to a link put a link to a page named "toc"
        // where the outline belonged, so the two features could not be on at
        // the same time. Link a page actually named `toc` with `[[toc|toc]]`
        // or an ordinary Markdown link.
        if !embed && inner.eq_ignore_ascii_case("toc") {
            out.push_str(&segment[literal_start..close + 2]);
            cursor = close + 2;
            continue;
        }

        let (target, label) = inner
            .split_once('|')
            .map_or((inner, None), |(target, label)| (target.trim(), Some(label.trim())));
        let target = target.trim();
        let label =
            label.filter(|value| !value.is_empty()).unwrap_or_else(|| default_wiki_label(target));
        let url = wiki_target_to_url(target, &options.base_url, &headings);
        if embed {
            out.push_str("![");
        } else {
            out.push('[');
        }
        escape_markdown_link_text(label, out);
        out.push_str("](");
        out.push_str(&url);
        out.push(')');
        cursor = close + 2;
    }
    out.push_str(&segment[cursor..]);
}

/// Whether the byte at `at` follows an odd run of backslashes.
pub(super) fn is_backslash_escaped(bytes: &[u8], at: usize) -> bool {
    bytes[..at].iter().rev().take_while(|byte| **byte == b'\\').count() % 2 == 1
}

fn wiki_target_to_url<'a>(
    target: &str,
    base_url: &str,
    headings: impl Fn() -> &'a LocalHeadings,
) -> String {
    if let Some(fragment) = target.strip_prefix('#') {
        if fragment.is_empty() || headings().ids.contains(fragment) {
            return target.to_string();
        }
        if let Some(id) = headings().by_text.get(fragment) {
            return format!("#{id}");
        }
        // Unknown single tokens may be literal HTML IDs. Heading attributes
        // cannot contain whitespace, so multi-word fragments are heading text.
        if fragment.contains(char::is_whitespace) {
            return format!("#{}", ox_content_renderer::slugify_heading(fragment.trim()));
        }
        return target.to_string();
    }
    if target.starts_with("http://")
        || target.starts_with("https://")
        || target.starts_with("mailto:")
    {
        return percent_encode_spaces(target);
    }

    let (path, anchor) =
        target.split_once('#').map_or((target, None), |(path, anchor)| (path, Some(anchor)));
    let mut normalized = path.trim().trim_end_matches(".md").trim_end_matches("/index").to_string();
    if normalized.is_empty() {
        normalized.push('/');
    }
    let mut url = join_base_url(base_url, &normalized);
    if let Some(anchor) = anchor
        && !anchor.is_empty()
    {
        url.push('#');
        slugify_anchor(anchor, &mut url);
    }
    percent_encode_spaces(&url)
}

fn join_base_url(base_url: &str, path: &str) -> String {
    if path.starts_with('/') {
        let base = base_url.trim_end_matches('/');
        if base.is_empty() || base == "/" { path.to_string() } else { format!("{base}{path}") }
    } else {
        let base = if base_url.is_empty() { "/" } else { base_url };
        format!("{}/{}", base.trim_end_matches('/'), path)
    }
}

fn default_wiki_label(target: &str) -> &str {
    let path = target.split('#').next().unwrap_or(target).trim();
    path.rsplit('/').next().filter(|value| !value.is_empty()).unwrap_or(target)
}

fn escape_markdown_link_text(value: &str, out: &mut String) {
    for ch in value.chars() {
        if matches!(ch, '[' | ']') {
            out.push('\\');
        }
        out.push(ch);
    }
}

/// The renderer's own heading slug, so `[[Page#.env files]]` points at the
/// id `## .env files` gets (`env-files`). A separate copy started without a
/// pending separator and produced `-env-files`, a fragment no heading has.
fn slugify_anchor(value: &str, out: &mut String) {
    out.push_str(&ox_content_renderer::slugify_heading(value.trim()));
}

fn percent_encode_spaces(value: &str) -> String {
    if !value.contains(' ') {
        return value.to_string();
    }
    value.replace(' ', "%20")
}
