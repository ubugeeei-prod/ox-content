//! Leaves emphasis delimiters inside GFM bare URLs as literal text.
//!
//! Run after inline constructs and entities are parsed, before emphasis is
//! paired. Scan the same contiguous text sequences as the autolink post-pass:
//! code, links and other non-text nodes end a sequence, and decoded entities
//! supply the actual URL terminators. Each node and delimiter is visited once.

use compact_str::CompactString;
use ox_content_ast::Node;

use super::super::emphasis::Delimiter;
use super::AutolinkScan;
use super::candidate::CandidateScan;

pub(in crate::parser::inline) fn protect_delimiters(
    children: &[Node<'_>],
    delimiters: &mut [Delimiter],
    scan: AutolinkScan,
) {
    crate::profile_span_detail!("parser::gfm_autolink_guard");
    let mut node = 0;
    let mut delimiter = 0;
    while node < children.len() && delimiter < delimiters.len() {
        if !matches!(children[node], Node::Text(_)) {
            node += 1;
            continue;
        }
        let start = node;
        while node < children.len() && matches!(children[node], Node::Text(_)) {
            node += 1;
        }
        let first = delimiter;
        while delimiter < delimiters.len() && delimiters[delimiter].node_index() < node {
            delimiter += 1;
        }
        if first == delimiter {
            continue;
        }

        let mut value = CompactString::default();
        for child in &children[start..node] {
            if let Node::Text(text) = child {
                value.push_str(text.value);
            }
        }
        let mut candidates = CandidateScan::new(&value, scan);
        let mut candidate = candidates.next();
        let mut text_node = start;
        let mut text_offset = 0;
        for delimiter in &mut delimiters[first..delimiter] {
            while text_node < delimiter.node_index() {
                if let Node::Text(text) = &children[text_node] {
                    text_offset += text.value.len();
                }
                text_node += 1;
            }
            while candidate.as_ref().is_some_and(|url| url.end <= text_offset) {
                candidate = candidates.next();
            }
            if candidate.as_ref().is_some_and(|url| {
                url.href_prefix != "mailto:" && url.start < text_offset && text_offset < url.end
            }) {
                delimiter.keep_literal();
            }
        }
    }
}
