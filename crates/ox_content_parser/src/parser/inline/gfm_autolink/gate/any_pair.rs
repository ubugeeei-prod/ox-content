//! The no-candidate fast path of the gate.
//!
//! Most blocks hold no `@`, `ww` or `:/` at all, and for them the exact
//! scan's per-step lane bookkeeping is pure overhead: a short paragraph
//! paid for a two-step, a one-step and an overlapping last step, each with
//! its own movemask and branch. Here every step's pair test is ORed into
//! one accumulator and tested once per 64 bytes; the tail is a single step
//! ending exactly at the content's end. Steps may overlap: a lane read
//! twice tests the same pair twice. Only a block that answers yes goes on
//! to the exact scan.
//!
//! Contents of 9 to 16 bytes, too short for a vector step, test the same
//! pairs on two overlapping 8-byte words instead of byte by byte.

/// Whether any `@`, `ww` or `:/` starts in `bytes`, for 9 to 16 bytes.
#[inline]
pub(super) fn any_pair_word(bytes: &[u8]) -> bool {
    debug_assert!((9..=16).contains(&bytes.len()));
    let len = bytes.len();
    let word = |at: usize| {
        let mut buf = [0u8; 8];
        buf.copy_from_slice(&bytes[at..at + 8]);
        u64::from_le_bytes(buf)
    };
    // Pairs starting at 0..=7 and at len-9..=len-2: every start but the
    // last byte, which can only be an `@`.
    let hits = pair_hits(word(0), word(1)) | pair_hits(word(len - 9), word(len - 8));
    hits != 0 || bytes[len - 1] == b'@'
}

const LOW7: u64 = 0x7f7f_7f7f_7f7f_7f7f;
const HIGH: u64 = 0x8080_8080_8080_8080;

/// The high bit of every byte of `word` equal to `byte`, and nothing else:
/// the 7-bit add cannot carry into the next byte.
#[inline]
const fn eq_bytes(word: u64, byte: u8) -> u64 {
    let x = word ^ (byte as u64).wrapping_mul(0x0101_0101_0101_0101);
    !(((x & LOW7) + LOW7) | x) & HIGH
}

/// Lanes of `first` (bytes at `k`) and `second` (bytes at `k + 1`) where a
/// candidate pair starts.
#[inline]
const fn pair_hits(first: u64, second: u64) -> u64 {
    eq_bytes(first, b'@')
        | (eq_bytes(first, b'w') & eq_bytes(second, b'w'))
        | (eq_bytes(first, b':') & eq_bytes(second, b'/'))
}

#[cfg(target_arch = "aarch64")]
#[allow(unsafe_code)]
mod arch {
    use std::arch::aarch64::*;

    /// `0xFF` in every lane `k` where a pair starts at `p + k`.
    ///
    /// # Safety
    ///
    /// `p` must have 17 readable bytes.
    #[inline]
    pub(in super::super) unsafe fn pair_lanes(p: *const u8) -> uint8x16_t {
        // SAFETY: guaranteed by the caller; NEON is part of the aarch64
        // baseline.
        unsafe {
            let a = vld1q_u8(p);
            let b = vld1q_u8(p.add(1));
            let ww = vandq_u8(vceqq_u8(a, vdupq_n_u8(b'w')), vceqq_u8(b, vdupq_n_u8(b'w')));
            let colon = vandq_u8(vceqq_u8(a, vdupq_n_u8(b':')), vceqq_u8(b, vdupq_n_u8(b'/')));
            vorrq_u8(vceqq_u8(a, vdupq_n_u8(b'@')), vorrq_u8(ww, colon))
        }
    }

    /// Whether any `@`, `ww` or `:/` starts in `bytes`.
    ///
    /// # Safety
    ///
    /// `bytes` must be longer than 16 bytes.
    #[inline]
    pub(in super::super) unsafe fn any_pair(bytes: &[u8]) -> bool {
        let len = bytes.len();
        let p = bytes.as_ptr();
        let mut i = 0;
        // SAFETY: every step at `at` reads `[at, at + 17)`, inside `len`.
        unsafe {
            while i + 64 < len {
                let acc = vorrq_u8(
                    vorrq_u8(pair_lanes(p.add(i)), pair_lanes(p.add(i + 16))),
                    vorrq_u8(pair_lanes(p.add(i + 32)), pair_lanes(p.add(i + 48))),
                );
                if vmaxvq_u8(acc) != 0 {
                    return true;
                }
                i += 64;
            }
            let mut acc = pair_lanes(p.add(len - 17));
            while i + 16 < len {
                acc = vorrq_u8(acc, pair_lanes(p.add(i)));
                i += 16;
            }
            vmaxvq_u8(acc) != 0 || *p.add(len - 1) == b'@'
        }
    }
}

#[cfg(target_arch = "x86_64")]
#[allow(unsafe_code)]
mod arch {
    use std::arch::x86_64::*;

    /// `0xFF` in every lane `k` where a pair starts at `p + k`.
    ///
    /// # Safety
    ///
    /// `p` must have 17 readable bytes.
    #[inline]
    pub(in super::super) unsafe fn pair_lanes(p: *const u8) -> __m128i {
        // SAFETY: guaranteed by the caller; SSE2 is part of the x86-64
        // baseline.
        unsafe {
            let eq = |v: __m128i, b: u8| _mm_cmpeq_epi8(v, _mm_set1_epi8(b.cast_signed()));
            let a = _mm_loadu_si128(p.cast());
            let b = _mm_loadu_si128(p.add(1).cast());
            let ww = _mm_and_si128(eq(a, b'w'), eq(b, b'w'));
            let colon = _mm_and_si128(eq(a, b':'), eq(b, b'/'));
            _mm_or_si128(eq(a, b'@'), _mm_or_si128(ww, colon))
        }
    }

    /// Whether any `@`, `ww` or `:/` starts in `bytes`.
    ///
    /// # Safety
    ///
    /// `bytes` must be longer than 16 bytes.
    #[inline]
    pub(in super::super) unsafe fn any_pair(bytes: &[u8]) -> bool {
        let len = bytes.len();
        let p = bytes.as_ptr();
        let mut i = 0;
        // SAFETY: every step at `at` reads `[at, at + 17)`, inside `len`.
        unsafe {
            while i + 64 < len {
                let acc = _mm_or_si128(
                    _mm_or_si128(pair_lanes(p.add(i)), pair_lanes(p.add(i + 16))),
                    _mm_or_si128(pair_lanes(p.add(i + 32)), pair_lanes(p.add(i + 48))),
                );
                if _mm_movemask_epi8(acc) != 0 {
                    return true;
                }
                i += 64;
            }
            let mut acc = pair_lanes(p.add(len - 17));
            while i + 16 < len {
                acc = _mm_or_si128(acc, pair_lanes(p.add(i)));
                i += 16;
            }
            _mm_movemask_epi8(acc) != 0 || *p.add(len - 1) == b'@'
        }
    }
}

#[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
pub(super) use arch::{any_pair, pair_lanes};
