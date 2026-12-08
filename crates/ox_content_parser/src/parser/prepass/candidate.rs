//! The cheap gate in front of the definition pre-pass.

use memchr::memrchr2;

use super::super::pair_scan::find_pair;
use super::super::reference::strip_quote_markers;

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
    // The first `]:` at or after `from`, the token every reference or
    // footnote definition contains.
    let next_closer = |from: usize| next_closer(bytes, from);
    let Some(mut closer) = next_closer(0) else {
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
        let Some(next) = next_closer(closer + 2) else {
            return false;
        };
        floor = closer + 1;
        floor_line_start = closer_line_start;
        closer = next;
    }
}

/// The first `]:` at or after `from`.
///
/// In real documents a `]` is a link's, followed by `(` or `[`, and links
/// are far apart, so jumping from `]` to `]` with `memchr` reads far fewer
/// instructions than testing every byte pair. Each miss restarts the
/// search, though, so bracket-dense text would pay a call per byte: after
/// [`DENSE_MISSES`] misses closer together than [`DENSE_GAP`] bytes, the
/// rest of the search tests pairs instead, exactly as it did before.
fn next_closer(bytes: &[u8], from: usize) -> Option<usize> {
    let mut at = from;
    let mut dense = 0;
    while let Some(offset) = memchr::memchr(b']', &bytes[at..]) {
        let found = at + offset;
        if bytes.get(found + 1) == Some(&b':') {
            return Some(found);
        }
        at = found + 1;
        if offset < DENSE_GAP {
            dense += 1;
            if dense == DENSE_MISSES {
                return find_pair(&bytes[at..], b']', b':').map(|pair| at + pair);
            }
        }
    }
    None
}

/// A miss this close to the previous `]` counts toward [`DENSE_MISSES`].
const DENSE_GAP: usize = 16;
/// Close misses after which [`next_closer`] switches to the pair scan.
const DENSE_MISSES: u32 = 8;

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

    use super::{has_definition_candidate, next_closer};
    use crate::parser::line_scan::line_end as scan_line_end;
    use crate::parser::pair_scan::find_pair;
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

    #[test]
    fn next_closer_matches_the_pair_scan_at_every_bracket_density() {
        // `]` runs from sparse (jumped with memchr) to dense (handed to the
        // pair scan), with and without a `]:` at every offset after them.
        let mut buf = [b'a'; 160];
        for gap in [0usize, 1, 7, 14, 15, 16, 17, 40] {
            for at in 0..buf.len() {
                for with_closer in [false, true] {
                    buf.fill(b'a');
                    let mut i = 0;
                    while i < at {
                        buf[i] = b']';
                        i += gap + 1;
                    }
                    if with_closer && at + 1 < buf.len() {
                        buf[at] = b']';
                        buf[at + 1] = b':';
                    }
                    for from in [0, 1, at / 2] {
                        let want = find_pair(&buf[from..], b']', b':').map(|pair| from + pair);
                        assert_eq!(next_closer(&buf, from), want, "gap {gap} at {at} from {from}");
                    }
                }
            }
        }
    }
}
