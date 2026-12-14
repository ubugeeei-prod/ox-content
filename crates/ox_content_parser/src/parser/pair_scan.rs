//! Whole-document searches for a two-byte needle.
//!
//! The pre-pass looks for `]:` across the whole source and for runs of
//! three fence bytes across every fenced block, and both used `memmem`
//! finders. For a needle this short a finder's packed-pair prefilter is the
//! whole search, but it is a general one: it picks two "rare" bytes by a
//! frequency table, verifies each candidate against the full needle, and
//! steps sixteen bytes at a time with a branch per step.
//!
//! Here the pair is tested directly: each step loads its bytes twice, one
//! byte apart, so lane `k` holds the pair starting at `k`, and one AND of
//! two compares answers sixty-four positions with one branch. A hit is
//! exact, so there is nothing to verify.

/// Offset of the first `first` that is immediately followed by `second`.
#[inline]
pub(in crate::parser) fn find_pair(bytes: &[u8], first: u8, second: u8) -> Option<usize> {
    #[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
    let from = {
        let (found, from) = vector::scan(bytes, first, second);
        if found.is_some() {
            return found;
        }
        from
    };
    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    let from = 0;
    find_pair_bytes(bytes, from, first, second)
}

/// Offset of the first run of three `byte`s.
#[inline]
pub(in crate::parser) fn find_triple(bytes: &[u8], byte: u8) -> Option<usize> {
    let mut from = 0;
    while let Some(offset) = find_pair(&bytes[from..], byte, byte) {
        let at = from + offset;
        if bytes.get(at + 2) == Some(&byte) {
            return Some(at);
        }
        // `at + 1` cannot start a run either: its third byte is the one
        // that just failed.
        from = at + 2;
    }
    None
}

/// Byte-at-a-time form of [`find_pair`] over `bytes[from..]`.
fn find_pair_bytes(bytes: &[u8], from: usize, first: u8, second: u8) -> Option<usize> {
    let mut at = from;
    while let Some(offset) = bytes.get(at..).and_then(|rest| memchr::memchr(first, rest)) {
        let found = at + offset;
        if bytes.get(found + 1) == Some(&second) {
            return Some(found);
        }
        at = found + 1;
    }
    None
}

#[cfg(kani)]
mod kani_proofs;

#[cfg(target_arch = "aarch64")]
#[allow(unsafe_code)]
mod vector {
    use std::arch::aarch64::*;

    /// Runs whole steps of sixty-four and then sixteen pair starts. Returns
    /// the first match, or where the byte loop has to continue.
    pub(super) fn scan(bytes: &[u8], first: u8, second: u8) -> (Option<usize>, usize) {
        let len = bytes.len();
        let base = bytes.as_ptr();
        let mut i = 0;
        // SAFETY: NEON is part of the aarch64 baseline. A step of `n` pair
        // starts at `i` reads `[i, i + n + 1)`, and each loop runs only
        // while that is inside `len`.
        unsafe {
            let want_first = vdupq_n_u8(first);
            let want_second = vdupq_n_u8(second);
            let pairs = |at: usize| {
                vandq_u8(
                    vceqq_u8(vld1q_u8(base.add(at)), want_first),
                    vceqq_u8(vld1q_u8(base.add(at + 1)), want_second),
                )
            };
            let narrow = |m: uint8x16_t| {
                vget_lane_u64(vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(m), 4)), 0)
            };
            while i + 65 <= len {
                let m = [pairs(i), pairs(i + 16), pairs(i + 32), pairs(i + 48)];
                if vmaxvq_u8(vorrq_u8(vorrq_u8(m[0], m[1]), vorrq_u8(m[2], m[3]))) != 0 {
                    for (k, lane) in m.into_iter().enumerate() {
                        let mask = narrow(lane);
                        if mask != 0 {
                            return (Some(i + 16 * k + (mask.trailing_zeros() / 4) as usize), i);
                        }
                    }
                }
                i += 64;
            }
            while i + 17 <= len {
                let mask = narrow(pairs(i));
                if mask != 0 {
                    return (Some(i + (mask.trailing_zeros() / 4) as usize), i);
                }
                i += 16;
            }
        }
        (None, i)
    }
}

#[cfg(target_arch = "x86_64")]
#[allow(unsafe_code)]
mod vector {
    use std::arch::x86_64::*;

    /// Runs whole steps of sixty-four and then sixteen pair starts. Returns
    /// the first match, or where the byte loop has to continue.
    pub(super) fn scan(bytes: &[u8], first: u8, second: u8) -> (Option<usize>, usize) {
        let len = bytes.len();
        let base = bytes.as_ptr();
        let mut i = 0;
        // SAFETY: SSE2 is part of the x86-64 baseline. A step of `n` pair
        // starts at `i` reads `[i, i + n + 1)`, and each loop runs only
        // while that is inside `len`.
        unsafe {
            let want_first = _mm_set1_epi8(first.cast_signed());
            let want_second = _mm_set1_epi8(second.cast_signed());
            let pairs = |at: usize| {
                _mm_and_si128(
                    _mm_cmpeq_epi8(_mm_loadu_si128(base.add(at).cast()), want_first),
                    _mm_cmpeq_epi8(_mm_loadu_si128(base.add(at + 1).cast()), want_second),
                )
            };
            while i + 65 <= len {
                let m = [pairs(i), pairs(i + 16), pairs(i + 32), pairs(i + 48)];
                let any = _mm_or_si128(_mm_or_si128(m[0], m[1]), _mm_or_si128(m[2], m[3]));
                if _mm_movemask_epi8(any) != 0 {
                    for (k, lane) in m.into_iter().enumerate() {
                        let mask = _mm_movemask_epi8(lane);
                        if mask != 0 {
                            return (Some(i + 16 * k + mask.trailing_zeros() as usize), i);
                        }
                    }
                }
                i += 64;
            }
            while i + 17 <= len {
                let mask = _mm_movemask_epi8(pairs(i));
                if mask != 0 {
                    return (Some(i + mask.trailing_zeros() as usize), i);
                }
                i += 16;
            }
        }
        (None, i)
    }
}

#[cfg(test)]
mod tests {
    use super::{find_pair, find_pair_bytes, find_triple};

    fn reference_pair(bytes: &[u8], first: u8, second: u8) -> Option<usize> {
        bytes.windows(2).position(|w| w == [first, second])
    }

    #[test]
    fn matches_reference_at_every_offset() {
        for len in 0..150usize {
            for at in 0..len {
                for (first, second) in [(b']', b':'), (b'`', b'`')] {
                    let mut storage = [b'x'; 152];
                    storage[at] = first;
                    if at + 1 < len {
                        storage[at + 1] = second;
                    }
                    let buffer = &storage[..len];
                    assert_eq!(
                        find_pair(buffer, first, second),
                        reference_pair(buffer, first, second),
                        "len {len} at {at}"
                    );
                    assert_eq!(
                        find_pair_bytes(buffer, 0, first, second),
                        reference_pair(buffer, first, second)
                    );
                    // A lone first byte at every offset, with the pair later.
                    storage[len] = first;
                    storage[len + 1] = second;
                    let buffer = &storage[..len + 2];
                    assert_eq!(
                        find_pair(buffer, first, second),
                        reference_pair(buffer, first, second)
                    );
                }
            }
        }
    }

    #[test]
    fn finds_runs_of_three() {
        for source in ["", "``", "`` ``", "a```b", "`` ```", "````", "x`x``x```", "~~ ~~~"] {
            let bytes = source.as_bytes();
            for byte in *b"`~" {
                let expected = bytes.windows(3).position(|w| w == [byte; 3]);
                assert_eq!(find_triple(bytes, byte), expected, "{source:?}");
            }
        }
    }
}
