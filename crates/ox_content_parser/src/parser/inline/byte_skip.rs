//! Vector skips over bytes the link scanners ignore.
//!
//! Two inline loops used to classify every byte through a `match`: the
//! bracket balancer, which walks link text to its `]`, and the bare
//! destination scanner, which walks a URL to its `)` or whitespace. In both,
//! almost every byte takes the "advance by one" arm, so the loop retired a
//! load, a handful of compares and a taken branch per byte of prose or URL.
//!
//! Each function here answers "where is the next byte the loop must look
//! at", sixteen bytes per step: a few lane compares OR'd together, narrowed
//! to a 64-bit mask (`shrn` on aarch64, `movemask` on x86-64), and a
//! trailing-zero count. The caller then runs its unchanged `match` on that
//! one byte. Short remainders re-test an overlapping final vector, and
//! inputs shorter than a vector use the same byte tables the vector paths
//! are tested against.

/// `\`, `` ` ``, `<`, `[`, `]`: the bytes `bracket_step` treats specially.
static BRACKET: [bool; 256] = {
    let mut t = [false; 256];
    t[b'\\' as usize] = true;
    t[b'`' as usize] = true;
    t[b'<' as usize] = true;
    t[b'[' as usize] = true;
    t[b']' as usize] = true;
    t
};

/// Bytes that end or alter a bare link destination: ASCII whitespace and
/// controls (every byte up to space, plus DEL), `\`, `&`, `(` and `)`.
static DESTINATION: [bool; 256] = {
    let mut t = [false; 256];
    let mut b = 0;
    while b <= 0x20 {
        t[b] = true;
        b += 1;
    }
    t[0x7F] = true;
    t[b'\\' as usize] = true;
    t[b'&' as usize] = true;
    t[b'(' as usize] = true;
    t[b')' as usize] = true;
    t
};

/// First offset in `from..limit` holding a byte `bracket_step` handles, or
/// `limit` when there is none.
#[inline]
pub(super) fn next_bracket_byte(bytes: &[u8], from: usize, limit: usize) -> usize {
    next_in::<true>(bytes, from, limit)
}

/// First offset at or after `from` holding a byte `parse_destination`
/// handles, or `bytes.len()` when there is none.
#[inline]
pub(super) fn next_destination_byte(bytes: &[u8], from: usize) -> usize {
    next_in::<false>(bytes, from, bytes.len())
}

#[inline]
fn next_in<const BRACKETS: bool>(bytes: &[u8], from: usize, limit: usize) -> usize {
    debug_assert!(from <= limit && limit <= bytes.len());
    #[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
    {
        if limit >= 16 && limit - from >= 8 {
            return vector::next::<BRACKETS>(bytes, from, limit);
        }
    }
    scalar::<BRACKETS>(bytes, from, limit)
}

#[inline]
fn scalar<const BRACKETS: bool>(bytes: &[u8], from: usize, limit: usize) -> usize {
    let table = if BRACKETS { &BRACKET } else { &DESTINATION };
    bytes[from..limit].iter().position(|&b| table[b as usize]).map_or(limit, |off| from + off)
}

#[cfg(kani)]
mod kani_proofs;

#[cfg(target_arch = "aarch64")]
#[allow(unsafe_code)]
mod vector {
    use std::arch::aarch64::*;

    /// Lane mask (four bits per lane) of the bytes the scanner must visit.
    #[inline]
    unsafe fn mask<const BRACKETS: bool>(v: uint8x16_t) -> u64 {
        // SAFETY: NEON is part of the aarch64 baseline.
        unsafe {
            let eq = |b: u8| vceqq_u8(v, vdupq_n_u8(b));
            let m = if BRACKETS {
                let brackets = vorrq_u8(eq(b'['), eq(b']'));
                vorrq_u8(vorrq_u8(brackets, eq(b'\\')), vorrq_u8(eq(b'`'), eq(b'<')))
            } else {
                // `(` and `)` differ only in bit 0.
                let parens = vceqq_u8(vorrq_u8(v, vdupq_n_u8(0x01)), vdupq_n_u8(b')'));
                let low = vcleq_u8(v, vdupq_n_u8(0x20));
                vorrq_u8(vorrq_u8(parens, low), vorrq_u8(eq(b'\\'), vorrq_u8(eq(b'&'), eq(0x7F))))
            };
            vget_lane_u64(vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(m), 4)), 0)
        }
    }

    pub(super) fn next<const BRACKETS: bool>(bytes: &[u8], from: usize, limit: usize) -> usize {
        debug_assert!(limit >= 16 && from <= limit && limit <= bytes.len());
        let p = bytes.as_ptr();
        let mut i = from;
        // SAFETY: loads read `[i, i + 16)` with `i + 16 <= limit`, or
        // `[limit - 16, limit)`; `limit <= bytes.len()` bounds both.
        unsafe {
            while i + 16 <= limit {
                let m = mask::<BRACKETS>(vld1q_u8(p.add(i)));
                if m != 0 {
                    return i + (m.trailing_zeros() / 4) as usize;
                }
                i += 16;
            }
            if i < limit {
                let base = limit - 16;
                let m = mask::<BRACKETS>(vld1q_u8(p.add(base))) & (u64::MAX << ((i - base) * 4));
                if m != 0 {
                    return base + (m.trailing_zeros() / 4) as usize;
                }
            }
        }
        limit
    }
}

#[cfg(target_arch = "x86_64")]
#[allow(unsafe_code)]
mod vector {
    use std::arch::x86_64::*;

    /// Lane mask (one bit per lane) of the bytes the scanner must visit.
    #[inline]
    unsafe fn mask<const BRACKETS: bool>(v: __m128i) -> u32 {
        // SAFETY: SSE2 is part of the x86-64 baseline.
        unsafe {
            let splat = |b: u8| _mm_set1_epi8(b.cast_signed());
            let eq = |b: u8| _mm_cmpeq_epi8(v, splat(b));
            let m = if BRACKETS {
                let brackets = _mm_or_si128(eq(b'['), eq(b']'));
                _mm_or_si128(_mm_or_si128(brackets, eq(b'\\')), _mm_or_si128(eq(b'`'), eq(b'<')))
            } else {
                let parens = _mm_cmpeq_epi8(_mm_or_si128(v, splat(0x01)), splat(b')'));
                // Unsigned `v <= 0x20` as `min(v, 0x20) == v`.
                let low = _mm_cmpeq_epi8(_mm_min_epu8(v, splat(0x20)), v);
                _mm_or_si128(
                    _mm_or_si128(parens, low),
                    _mm_or_si128(eq(b'\\'), _mm_or_si128(eq(b'&'), eq(0x7F))),
                )
            };
            _mm_movemask_epi8(m).cast_unsigned()
        }
    }

    pub(super) fn next<const BRACKETS: bool>(bytes: &[u8], from: usize, limit: usize) -> usize {
        debug_assert!(limit >= 16 && from <= limit && limit <= bytes.len());
        let p = bytes.as_ptr();
        let mut i = from;
        // SAFETY: as in the aarch64 path, every load stays inside
        // `[0, limit)`.
        unsafe {
            while i + 16 <= limit {
                let m = mask::<BRACKETS>(_mm_loadu_si128(p.add(i).cast()));
                if m != 0 {
                    return i + m.trailing_zeros() as usize;
                }
                i += 16;
            }
            if i < limit {
                let base = limit - 16;
                let m = mask::<BRACKETS>(_mm_loadu_si128(p.add(base).cast()))
                    & (u32::MAX << (i - base));
                if m != 0 {
                    return base + m.trailing_zeros() as usize;
                }
            }
        }
        limit
    }
}

#[cfg(test)]
mod tests {
    use super::{next_bracket_byte, next_destination_byte, scalar};

    #[test]
    fn vector_paths_match_the_byte_tables() {
        // Every byte value at every lane of inputs around the vector width,
        // with every start offset, against the scalar table walk.
        for len in [1usize, 7, 8, 15, 16, 17, 31, 32, 33, 47, 70] {
            for needle in 0..=255u8 {
                for at in [0, len / 2, len - 1] {
                    let mut buf = [b'a'; 70];
                    let hay = &mut buf[..len];
                    hay[at] = needle;
                    for from in 0..len {
                        for limit in [len, len.saturating_sub(3).max(from)] {
                            assert_eq!(
                                next_bracket_byte(hay, from, limit),
                                scalar::<true>(hay, from, limit),
                                "bracket len {len} byte {needle:#04x} at {at} from {from}..{limit}"
                            );
                        }
                        assert_eq!(
                            next_destination_byte(hay, from),
                            scalar::<false>(hay, from, len),
                            "destination len {len} byte {needle:#04x} at {at} from {from}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn sets_hold_exactly_the_scanned_bytes() {
        for b in 0..=255u8 {
            let hay = [b];
            let bracket = matches!(b, b'\\' | b'`' | b'<' | b'[' | b']');
            let destination = b <= 0x20 || matches!(b, 0x7F | b'\\' | b'&' | b'(' | b')');
            assert_eq!(scalar::<true>(&hay, 0, 1) == 0, bracket, "bracket {b:#04x}");
            assert_eq!(scalar::<false>(&hay, 0, 1) == 0, destination, "destination {b:#04x}");
        }
    }
}
