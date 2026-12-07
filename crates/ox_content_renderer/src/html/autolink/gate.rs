//! `://` presence test for the default autolink gate.
//!
//! The gate runs once per text node, and text nodes are short: the median is
//! well under a vector wide. `memmem::Finder::find` spends most of a call
//! that size choosing a strategy (Rabin-Karp below two vectors, the
//! packed-pair prefilter above), which made the gate cost more than the
//! escaping it was protecting on ordinary prose.
//!
//! A three-byte needle is short enough to compare outright instead. Three
//! loads, one byte apart, line each candidate `:` up with the two bytes after
//! it, so one AND of three lane compares answers the question for sixteen
//! positions at once with no candidate verification and no false positives.
//! Inputs shorter than that use a SWAR word test for `:`, which is rare in
//! prose, and confirm each hit with two byte compares.

const ONES: u64 = 0x0101_0101_0101_0101;
const HIGH: u64 = 0x8080_8080_8080_8080;
const COLONS: u64 = (b':' as u64) * ONES;

/// Whether `hay` contains `://`.
#[inline]
pub(super) fn contains_colon_slash_slash(hay: &[u8]) -> bool {
    #[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
    {
        if hay.len() >= VECTOR_SPAN {
            return contains_vector(hay);
        }
    }
    contains_swar(hay)
}

/// Bytes one vector iteration reads: sixteen candidate positions plus the
/// two bytes the last candidate needs after it.
#[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
const VECTOR_SPAN: usize = 18;

#[cfg(target_arch = "aarch64")]
#[allow(unsafe_code)]
fn contains_vector(hay: &[u8]) -> bool {
    use std::arch::aarch64::*;
    let len = hay.len();
    debug_assert!(len >= VECTOR_SPAN);
    // SAFETY: every load reads 16 bytes starting at most `len - 18 + 2`, so
    // it ends at or before `len`.
    unsafe {
        let p = hay.as_ptr();
        let colon = vdupq_n_u8(b':');
        let slash = vdupq_n_u8(b'/');
        let hit = |at: usize| {
            let first = vceqq_u8(vld1q_u8(p.add(at)), colon);
            let second = vceqq_u8(vld1q_u8(p.add(at + 1)), slash);
            let third = vceqq_u8(vld1q_u8(p.add(at + 2)), slash);
            vmaxvq_u8(vandq_u8(vandq_u8(first, second), third)) != 0
        };
        let mut at = 0;
        while at + VECTOR_SPAN <= len {
            if hit(at) {
                return true;
            }
            at += 16;
        }
        // Overlapping tail: re-test the last full span. Positions already
        // cleared cannot match, so no masking is needed.
        at < len - 2 && hit(len - VECTOR_SPAN)
    }
}

#[cfg(target_arch = "x86_64")]
#[allow(unsafe_code)]
fn contains_vector(hay: &[u8]) -> bool {
    use std::arch::x86_64::*;
    let len = hay.len();
    debug_assert!(len >= VECTOR_SPAN);
    // SAFETY: SSE2 is part of the x86-64 baseline, and every load reads 16
    // bytes starting at most `len - 18 + 2`, so it ends at or before `len`.
    unsafe {
        let p = hay.as_ptr();
        let colon = _mm_set1_epi8(b':'.cast_signed());
        let slash = _mm_set1_epi8(b'/'.cast_signed());
        let hit = |at: usize| {
            let first = _mm_cmpeq_epi8(_mm_loadu_si128(p.add(at).cast()), colon);
            let second = _mm_cmpeq_epi8(_mm_loadu_si128(p.add(at + 1).cast()), slash);
            let third = _mm_cmpeq_epi8(_mm_loadu_si128(p.add(at + 2).cast()), slash);
            _mm_movemask_epi8(_mm_and_si128(_mm_and_si128(first, second), third)) != 0
        };
        let mut at = 0;
        while at + VECTOR_SPAN <= len {
            if hit(at) {
                return true;
            }
            at += 16;
        }
        at < len - 2 && hit(len - VECTOR_SPAN)
    }
}

/// Word-at-a-time fallback for short inputs and other targets.
///
/// `has_zero` can flag a spurious lane above a genuine match, so each flagged
/// lane is confirmed against the bytes themselves; a lane is never missed.
fn contains_swar(hay: &[u8]) -> bool {
    let len = hay.len();
    if len < 3 {
        return false;
    }
    let confirm = |at: usize| at + 2 < len && hay[at] == b':' && hay[at + 1..at + 3] == *b"//";
    if len < 8 {
        return (0..len - 2).any(confirm);
    }
    let mut word_at = 0;
    loop {
        // The last word overlaps the previous one; re-confirming a lane
        // twice is harmless.
        let base = word_at.min(len - 8);
        let mut chunk = [0u8; 8];
        chunk.copy_from_slice(&hay[base..base + 8]);
        let word = u64::from_le_bytes(chunk) ^ COLONS;
        let mut mask = word.wrapping_sub(ONES) & !word & HIGH;
        while mask != 0 {
            if confirm(base + (mask.trailing_zeros() / 8) as usize) {
                return true;
            }
            mask &= mask - 1;
        }
        if base + 8 >= len {
            return false;
        }
        word_at += 8;
    }
}

#[cfg(test)]
mod tests {
    use super::{contains_colon_slash_slash, contains_swar};

    fn reference(hay: &[u8]) -> bool {
        hay.windows(3).any(|w| w == b"://")
    }

    #[test]
    fn matches_a_window_scan_at_every_length_and_offset() {
        for len in 0usize..80 {
            for at in 0..len.saturating_sub(2) {
                let mut hay = vec![b'a'; len];
                hay[at..at + 3].copy_from_slice(b"://");
                assert!(contains_colon_slash_slash(&hay), "len {len} at {at}");
                assert!(contains_swar(&hay), "swar len {len} at {at}");
            }
            let clean = vec![b'a'; len];
            assert!(!contains_colon_slash_slash(&clean), "clean len {len}");
        }
    }

    #[test]
    fn rejects_near_misses_and_truncated_tails() {
        for hay in [
            &b"Note: see / and //"[..],
            b"a:/ /b:// "[..9].as_ref(),
            b"::::::::::::::::::::/:/:/:/:/",
            b"ends with a colon slash :/",
            b"ends with a bare colon at the very end of text:",
            b"\xff:\xff/\xff/ :;// :/; ;:/",
        ] {
            assert_eq!(contains_colon_slash_slash(hay), reference(hay), "{hay:?}");
            assert_eq!(contains_swar(hay), reference(hay), "swar {hay:?}");
        }
        for hay in [&b"x://"[..], b"https://example.com", b"see :::// here and more text"] {
            assert!(contains_colon_slash_slash(hay), "{hay:?}");
        }
    }

    #[test]
    fn borrow_lanes_after_a_colon_do_not_hide_a_later_match() {
        // `;` is `:` + 1: the classic `has_zero` borrow lights its lane only
        // above a real `:` lane, and confirmation must still reach the match.
        let hay = b":;;;;;;;://";
        assert!(contains_swar(hay));
        assert!(contains_colon_slash_slash(hay));
    }
}
