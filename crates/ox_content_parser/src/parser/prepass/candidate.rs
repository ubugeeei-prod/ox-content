//! The cheap gate in front of the definition pre-pass.

use std::sync::LazyLock;

use memchr::{memmem, memrchr2};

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
///
/// The search is driven by the closers, not the openers. Every `[` of a
/// linked document used to cost a `memchr` and a `memrchr2` call, so a
/// document whose only definitions sit at its end paid for every link in
/// front of them. A `]:` is rare outside definitions, and the openers that
/// can pair with one sit in a short window behind it: after the previous
/// `]:` (an opener's first `]:` is the one that counts), and no more than
/// 1,001 bytes back unless it opens a footnote on the closer's own line.
/// The windows of successive closers do not overlap, so the whole gate
/// reads each byte a bounded number of times.
pub(super) fn has_definition_candidate(source: &str, footnotes: bool) -> bool {
    let bytes = source.as_bytes();
    // One past the previous `]:`, and where the line holding it starts.
    let mut floor = 0;
    let mut floor_line_start = 0;
    let mut closers = DEF_CLOSER.find_iter(bytes);
    let Some(mut closer) = closers.next() else {
        return false;
    };
    loop {
        // The line holding the closer starts after the last line ending in
        // `floor..closer`, or with the previous closer's line when there is
        // none in between.
        let mut line_start = memrchr2(b'\n', b'\r', &bytes[floor..closer])
            .map_or(floor_line_start, |at| floor + at + 1);
        let closer_line_start = line_start;
        if let Some(open) = line_opener(source, line_start, closer).filter(|&open| open >= floor) {
            let footnote = footnotes && bytes.get(open + 1) == Some(&b'^');
            // A footnote label runs to the end of its own line, which holds
            // this closer; a reference label is at most 1,000 bytes.
            if footnote || closer - open <= MAX_LABEL_REACH {
                return true;
            }
        }
        // Lines above the closer's: only a reference opener can reach it.
        let reach = closer.saturating_sub(MAX_LABEL_REACH).max(floor);
        while line_start > reach {
            let end = line_start - 1;
            line_start = match memrchr2(b'\n', b'\r', &bytes[floor..end]) {
                Some(at) => floor + at + 1,
                None if floor == 0 => 0,
                // That line holds the previous closer, and an opener on it
                // sits in front of that closer, below `floor`.
                None => break,
            };
            if let Some(open) = line_opener(source, line_start, end)
                && open >= reach
                && !(footnotes && bytes.get(open + 1) == Some(&b'^'))
            {
                return true;
            }
        }
        let Some(next) = closers.next() else {
            return false;
        };
        floor = closer + 1;
        floor_line_start = closer_line_start;
        closer = next;
    }
}

/// How far a reference opener may sit before its `]:`: the bracket, at most
/// 1,000 label bytes, then the closing bracket.
const MAX_LABEL_REACH: usize = 1001;

/// The `[` that opens the line starting at `line_start`, when everything in
/// front of it is quote markers and at most three spaces of indent, looking
/// no further than `before`.
fn line_opener(source: &str, line_start: usize, before: usize) -> Option<usize> {
    let bytes = source.as_bytes();
    // Only spaces and `>` can precede a valid opener, so the first other
    // byte is the only candidate.
    let open = line_start
        + bytes[line_start..before].iter().position(|&byte| byte != b' ' && byte != b'>')?;
    let prefix = strip_quote_markers(&source[line_start..open]);
    (bytes[open] == b'[' && prefix.len() <= 3 && prefix.bytes().all(|byte| byte == b' '))
        .then_some(open)
}

#[cfg(test)]
mod tests {
    use memchr::{memchr, memmem, memrchr2};

    use super::has_definition_candidate;
    use crate::parser::line_scan::line_end as scan_line_end;
    use crate::parser::reference::strip_quote_markers;

    /// The opener-driven gate this one replaced.
    fn reference(source: &str, footnotes: bool) -> bool {
        let bytes = source.as_bytes();
        // Absolute offset of the first `]:` at or after the current opener's
        // label start. Openers only move forward, so this cursor does too: the
        // whole gate reads every byte at most once for `]:`, instead of building
        // a one-shot searcher and rescanning up to 1,003 bytes per opener.
        let Some(mut closer) = memmem::find(bytes, b"]:") else {
            return false;
        };
        let Some(mut open) = memchr(b'[', bytes) else {
            return false;
        };

        let mut line_start = line_start_before(bytes, open);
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
                    let Some(next) = memmem::find(&bytes[open + 1..], b"]:") else {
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
                line_start = line_start_before(bytes, open);
            }
        }
    }

    fn line_start_before(bytes: &[u8], before: usize) -> usize {
        memrchr2(b'\n', b'\r', &bytes[..before]).map_or(0, |off| off + 1)
    }

    /// Deterministic xorshift, so a failure names its own input.
    fn next(state: &mut u64) -> u64 {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        *state
    }

    #[test]
    fn matches_the_opener_driven_gate() {
        // Every byte either gate looks at, weighted toward the structural
        // ones so most inputs hold several openers and closers.
        const ALPHABET: &[u8] = b"[[[]]]:::^^  >>\n\n\r\ta";
        let mut state = 0x9E37_79B9_7F4A_7C15;
        let mut source = compact_str::CompactString::default();
        for _ in 0..200_000 {
            source.clear();
            let len = (next(&mut state) % 40) as usize;
            for _ in 0..len {
                source.push(char::from(
                    ALPHABET[(next(&mut state) % ALPHABET.len() as u64) as usize],
                ));
            }
            for footnotes in [false, true] {
                assert_eq!(
                    has_definition_candidate(&source, footnotes),
                    reference(&source, footnotes),
                    "{source:?} footnotes={footnotes}"
                );
            }
        }
    }

    #[test]
    fn matches_the_opener_driven_gate_across_the_label_reach() {
        // Openers on earlier lines, at and around the 1,001-byte reach, with
        // decoy closers in front.
        for decoy in ["", "x]: y\n", "[a]: \n"] {
            for len in 990_usize..1010 {
                for split in [0, 1, len / 2, len.saturating_sub(1)] {
                    let mut source = compact_str::CompactString::from(decoy);
                    source.push('[');
                    source.extend(std::iter::repeat_n('a', split));
                    source.push('\n');
                    source.extend(std::iter::repeat_n('b', len - split));
                    source.push_str("]: /url");
                    for footnotes in [false, true] {
                        assert_eq!(
                            has_definition_candidate(&source, footnotes),
                            reference(&source, footnotes),
                            "decoy {decoy:?} len {len} split {split}"
                        );
                    }
                }
            }
        }
    }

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
