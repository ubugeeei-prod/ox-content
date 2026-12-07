//! The cheap gate in front of the definition pre-pass.

use std::sync::LazyLock;

use memchr::{memchr, memmem, memrchr2};

use super::super::line_scan::line_end as scan_line_end;
use super::super::reference::strip_quote_markers;

/// Reused finder for the rare token every reference or footnote definition contains.
static DEF_CLOSER: LazyLock<memmem::Finder<'static>> = LazyLock::new(|| memmem::Finder::new("]:"));

/// Whether the source contains the minimum shape of a definition opener.
///
/// A bare `]:` anywhere is not enough: ordinary prose can mention the token
/// and force the much more expensive structural pre-pass. The opening `[` of
/// either a reference or footnote definition must begin a block line after
/// quote markers and at most three spaces. Reference labels are capped at
/// 1,000 bytes; footnote labels are line-bounded but have no length cap. This
/// scanner only proves that necessary shape exists; the full pre-pass remains
/// responsible for validating syntax and block context.
pub(super) fn has_definition_candidate(source: &str, footnotes: bool) -> bool {
    let bytes = source.as_bytes();
    // Absolute offset of the first `]:` at or after the current opener's
    // label start. Openers only move forward, so this cursor does too: the
    // whole gate reads every byte at most once for `]:`, instead of building
    // a one-shot searcher and rescanning up to 1,003 bytes per opener.
    let Some(mut closer) = DEF_CLOSER.find(bytes) else {
        return false;
    };
    let Some(mut open) = memchr(b'[', bytes) else {
        return false;
    };

    let mut line_start = previous_line_start(bytes, open);
    loop {
        let prefix = strip_quote_markers(&source[line_start..open]);
        if prefix.len() <= 3 && prefix.as_bytes().iter().all(|&byte| byte == b' ') {
            let candidate_end = if footnotes && bytes.get(open + 1) == Some(&b'^') {
                // Footnote labels cannot span lines, but unlike reference
                // labels their parser deliberately has no length cap.
                scan_line_end(bytes, open + 2)
            } else {
                // label_start..=closing bracket spans at most 1,001 bytes,
                // with one final byte needed for the colon after it.
                open.saturating_add(1003).min(bytes.len())
            };
            if closer <= open {
                let Some(next) = DEF_CLOSER.find(&bytes[open + 1..]) else {
                    // No `]:` remains, so no later opener can close either.
                    return false;
                };
                closer = open + 1 + next;
            }
            // Same as finding `]:` inside `open + 1..candidate_end`: the
            // first one at or after the label start must end by then.
            if closer + 2 <= candidate_end {
                return true;
            }
        }

        let search_start = open + 1;
        let Some(next) = memchr(b'[', &bytes[search_start..]) else {
            return false;
        };
        open = search_start + next;
        if memrchr2(b'\n', b'\r', &bytes[search_start..open]).is_some() {
            line_start = previous_line_start(bytes, open);
        }
    }
}

fn previous_line_start(bytes: &[u8], before: usize) -> usize {
    memrchr2(b'\n', b'\r', &bytes[..before]).map_or(0, |off| off + 1)
}

#[cfg(test)]
mod tests {
    use super::has_definition_candidate;

    #[test]
    fn definition_candidate_rejects_inline_prose_decoys() {
        let source = "Earlier [link](https://example.com).\n- Skip the scan when no `]:` exists.";
        assert!(!has_definition_candidate(source, false));
        assert!(!has_definition_candidate("    [indented]: /code", false));
    }

    #[test]
    fn definition_candidate_accepts_valid_block_prefixes() {
        for source in [
            "[plain]: /url",
            "   [indented]: /url",
            "> [quoted]: /url",
            "> > [nested]: /url",
            "[multi\nline]: /url",
            "[^footnote]: body",
        ] {
            assert!(has_definition_candidate(source, true), "missed {source:?}");
        }
    }

    #[test]
    fn definition_candidate_keeps_the_label_length_boundary() {
        fn definition_with_label_len(prefix: &str, len: usize) -> compact_str::CompactString {
            let mut source = compact_str::CompactString::with_capacity(prefix.len() + len + 7);
            source.push_str(prefix);
            source.extend(std::iter::repeat_n('a', len));
            source.push_str("]: /url");
            source
        }

        let max_label = definition_with_label_len("[", 1000);
        let too_long = definition_with_label_len("[", 1001);

        assert!(has_definition_candidate(&max_label, false));
        assert!(!has_definition_candidate(&too_long, false));

        let long_footnote = definition_with_label_len("[^", 1001);
        assert!(has_definition_candidate(&long_footnote, true));
        assert!(!has_definition_candidate(&long_footnote, false));
    }
}
