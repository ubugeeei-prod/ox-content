//! Single-pass vector escaping: classify and copy the same sixteen bytes.
//!
//! The scanning escaper reads the input twice — once in the classifier to
//! find the next flagged byte, then again inside `memmove` to copy the clean
//! run in front of it — and pays a libc call per run longer than sixteen
//! bytes. Here each vector is stored to the output as soon as it is loaded,
//! whether or not it is clean, and the output length only advances past the
//! lanes that were. A flagged lane is overwritten by its replacement, which
//! is itself written as one fixed eight-byte store from a padded table, and
//! the next load starts right after it.
//!
//! Storing a full vector at the tail of the output needs sixteen bytes of
//! spare capacity there. The loop keeps `spare >= remaining input + 16`:
//! a clean step consumes as many input bytes as it writes, and a flagged one
//! grows the output by at most five, after which the bound is re-checked.

use super::nibble::NibbleTables;

/// A replacement string padded to one eight-byte store.
#[derive(Clone, Copy)]
pub(super) struct Padded {
    bytes: [u8; 8],
    len: u8,
}

/// Builds the padded form of a replacement table at compile time.
pub(super) const fn padded(table: &[&str; 256]) -> [Padded; 256] {
    let mut out = [Padded { bytes: [0; 8], len: 0 }; 256];
    let mut b = 0;
    while b < 256 {
        let s = table[b].as_bytes();
        assert!(s.len() <= 8);
        let mut j = 0;
        while j < s.len() {
            out[b].bytes[j] = s[j];
            j += 1;
        }
        out[b].len = s.len() as u8;
        b += 1;
    }
    out
}

/// Escapes a prefix of `s` into `out` and returns its length, always a char
/// boundary. Fewer than sixteen bytes remain unprocessed; the caller
/// finishes them with the scanning escaper.
#[inline]
pub(super) fn escape_prefix(
    out: &mut String,
    s: &str,
    padded: &[Padded; 256],
    tables: &NibbleTables,
) -> usize {
    if s.len() < 16 {
        return 0;
    }
    #[cfg(target_arch = "aarch64")]
    {
        // SAFETY: NEON is part of the aarch64 baseline.
        #[allow(unsafe_code)]
        unsafe {
            escape_prefix_vector(out, s, padded, tables)
        }
    }
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("ssse3") {
            // SAFETY: guarded by the detection above.
            #[allow(unsafe_code)]
            unsafe {
                escape_prefix_vector(out, s, padded, tables)
            }
        } else {
            0
        }
    }
    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    {
        let _ = (out, padded, &tables.low, &tables.high);
        0
    }
}

/// # Safety
///
/// On x86-64 the caller must have verified SSSE3 support.
#[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
#[cfg_attr(target_arch = "x86_64", target_feature(enable = "ssse3"))]
#[allow(unsafe_code)]
unsafe fn escape_prefix_vector(
    out: &mut String,
    s: &str,
    padded: &[Padded; 256],
    tables: &NibbleTables,
) -> usize {
    let bytes = s.as_bytes();
    let len = bytes.len();
    let src = bytes.as_ptr();
    // SAFETY: loads read `[i, i + 16)` with `i + 16 <= len`. Stores land at
    // `out.len()` (tracked in `at`) and below `at + 16`, which the spare
    // capacity bound described in the module docs keeps inside the buffer;
    // an eight-byte replacement store sits below that same bound. Only whole
    // input bytes are counted into the length, and the final length is moved
    // back to a char boundary of `s`, so `out` stays UTF-8: every byte
    // between replacements is copied verbatim and every replacement is ASCII.
    unsafe {
        let vec = out.as_mut_vec();
        vec.reserve(len + 16);
        let mut at = vec.len();
        let mut dst = vec.as_mut_ptr();
        let mut capacity = vec.capacity();
        let classifier = Classifier::new(tables);
        let mut i = 0;
        while i + 16 <= len {
            let (v, mask) = classifier.load(src.add(i));
            Classifier::store(dst.add(at), v);
            if mask == 0 {
                at += 16;
                i += 16;
                continue;
            }
            let lane = Classifier::first_lane(mask);
            at += lane;
            let replacement = &padded[*src.add(i + lane) as usize];
            std::ptr::copy_nonoverlapping(replacement.bytes.as_ptr(), dst.add(at), 8);
            at += replacement.len as usize;
            i += lane + 1;
            if capacity - at < len - i + 16 {
                vec.set_len(at);
                vec.reserve(len - i + 16);
                dst = vec.as_mut_ptr();
                capacity = vec.capacity();
            }
        }
        // A step can end inside a multi-byte character. Those bytes were
        // copied verbatim (no escaped byte is >= 0x80), so stepping back
        // drops the same count from both sides.
        while !s.is_char_boundary(i) {
            i -= 1;
            at -= 1;
        }
        vec.set_len(at);
        i
    }
}

#[cfg(target_arch = "aarch64")]
struct Classifier {
    low: std::arch::aarch64::uint8x16_t,
    high: std::arch::aarch64::uint8x16_t,
}

#[cfg(target_arch = "aarch64")]
#[allow(unsafe_code)]
impl Classifier {
    #[inline]
    unsafe fn new(tables: &NibbleTables) -> Self {
        use std::arch::aarch64::*;
        // SAFETY: both tables are 16 bytes.
        unsafe { Self { low: vld1q_u8(tables.low.as_ptr()), high: vld1q_u8(tables.high.as_ptr()) } }
    }

    /// Loads sixteen bytes and returns them with a four-bits-per-lane mask
    /// of the flagged lanes.
    #[inline]
    unsafe fn load(&self, p: *const u8) -> (std::arch::aarch64::uint8x16_t, u64) {
        use std::arch::aarch64::*;
        // SAFETY: the caller guarantees 16 readable bytes at `p`.
        unsafe {
            let v = vld1q_u8(p);
            let lo = vqtbl1q_u8(self.low, vandq_u8(v, vdupq_n_u8(0x0F)));
            let hi = vqtbl1q_u8(self.high, vshrq_n_u8(v, 4));
            let m = vtstq_u8(lo, hi);
            (v, vget_lane_u64(vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(m), 4)), 0))
        }
    }

    #[inline]
    unsafe fn store(p: *mut u8, v: std::arch::aarch64::uint8x16_t) {
        // SAFETY: the caller guarantees 16 writable bytes at `p`.
        unsafe { std::arch::aarch64::vst1q_u8(p, v) }
    }

    #[inline]
    fn first_lane(mask: u64) -> usize {
        (mask.trailing_zeros() / 4) as usize
    }
}

#[cfg(target_arch = "x86_64")]
struct Classifier {
    low: std::arch::x86_64::__m128i,
    high: std::arch::x86_64::__m128i,
}

#[cfg(target_arch = "x86_64")]
#[allow(unsafe_code)]
impl Classifier {
    #[inline]
    #[target_feature(enable = "ssse3")]
    unsafe fn new(tables: &NibbleTables) -> Self {
        use std::arch::x86_64::*;
        // SAFETY: both tables are 16 bytes.
        unsafe {
            Self {
                low: _mm_loadu_si128(tables.low.as_ptr().cast()),
                high: _mm_loadu_si128(tables.high.as_ptr().cast()),
            }
        }
    }

    /// Loads sixteen bytes and returns them with a one-bit-per-lane mask of
    /// the flagged lanes.
    #[inline]
    #[target_feature(enable = "ssse3")]
    unsafe fn load(&self, p: *const u8) -> (std::arch::x86_64::__m128i, u64) {
        use std::arch::x86_64::*;
        // SAFETY: the caller guarantees 16 readable bytes at `p`.
        unsafe {
            let v = _mm_loadu_si128(p.cast());
            let nibble = _mm_set1_epi8(0x0F);
            let lo = _mm_shuffle_epi8(self.low, _mm_and_si128(v, nibble));
            let hi = _mm_shuffle_epi8(self.high, _mm_and_si128(_mm_srli_epi16(v, 4), nibble));
            let clean =
                _mm_movemask_epi8(_mm_cmpeq_epi8(_mm_and_si128(lo, hi), _mm_setzero_si128()));
            (v, u64::from((!clean & 0xFFFF).cast_unsigned()))
        }
    }

    #[inline]
    #[target_feature(enable = "ssse3")]
    unsafe fn store(p: *mut u8, v: std::arch::x86_64::__m128i) {
        // SAFETY: the caller guarantees 16 writable bytes at `p`.
        unsafe { std::arch::x86_64::_mm_storeu_si128(p.cast(), v) }
    }

    #[inline]
    fn first_lane(mask: u64) -> usize {
        mask.trailing_zeros() as usize
    }
}
