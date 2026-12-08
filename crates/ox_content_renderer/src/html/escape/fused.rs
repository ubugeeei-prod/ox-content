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
//!
//! The last few bytes, fewer than sixteen, take the same steps: the final
//! sixteen input bytes are loaded once and shifted down so the unprocessed
//! ones start at lane zero, with zeros — never flagged — shifted in above
//! them. That keeps the end of every string on the vector path instead of a
//! word-at-a-time scan and a separate copy per run, which used to cost as
//! much as the vector loop on the short text nodes most documents are made
//! of.

use super::nibble::NibbleTables;

/// A replacement string padded to one eight-byte store.
#[derive(Clone, Copy)]
pub(super) struct Padded {
    pub(super) bytes: [u8; 8],
    pub(super) len: u8,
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

/// Shuffle indices that move lane `k + j` to lane `j`: read sixteen of them
/// starting at `k`. An index with its top bit set selects zero on both
/// `vqtbl1q_u8` and `pshufb`.
static SHIFT_DOWN: [u8; 32] = {
    let mut t = [0x80; 32];
    let mut i = 0;
    while i < 16 {
        t[i] = i as u8;
        i += 1;
    }
    t
};

/// Escapes all of `s`, which is at least sixteen bytes long, into `out`.
/// Returns `None`, writing nothing, when the target has no vector unit to
/// do it with.
///
/// With `SCHEME`, `tables` and `padded` must also flag `:` and map it to
/// itself; the escape then stops at the first `://`, leaves `out` as it
/// found it, and returns `Some(false)`. Otherwise it returns `Some(true)`.
#[inline]
pub(super) fn escape_vector<const SCHEME: bool>(
    out: &mut String,
    s: &str,
    padded: &[Padded; 256],
    tables: &NibbleTables,
) -> Option<bool> {
    debug_assert!(s.len() >= 16);
    #[cfg(target_arch = "aarch64")]
    {
        // SAFETY: NEON is part of the aarch64 baseline.
        #[allow(unsafe_code)]
        unsafe {
            Some(escape_vector_unchecked::<SCHEME>(out, s, padded, tables))
        }
    }
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("ssse3") {
            // SAFETY: guarded by the detection above.
            #[allow(unsafe_code)]
            unsafe {
                Some(escape_vector_unchecked::<SCHEME>(out, s, padded, tables))
            }
        } else {
            None
        }
    }
    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    {
        let _ = (out, s, padded, &tables.low, &tables.high, &SHIFT_DOWN);
        None
    }
}

/// # Safety
///
/// `s` must be at least sixteen bytes long. On x86-64 the caller must have
/// verified SSSE3 support.
#[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
#[cfg_attr(target_arch = "x86_64", target_feature(enable = "ssse3"))]
#[allow(unsafe_code)]
unsafe fn escape_vector_unchecked<const SCHEME: bool>(
    out: &mut String,
    s: &str,
    padded: &[Padded; 256],
    tables: &NibbleTables,
) -> bool {
    let bytes = s.as_bytes();
    let len = bytes.len();
    let src = bytes.as_ptr();
    // SAFETY: loads read `[i, i + 16)` with `i + 16 <= len`, or the final
    // sixteen bytes, which `len >= 16` puts in bounds. Stores land at
    // `out.len()` (tracked in `at`) and below `at + 16`, which the spare
    // capacity bound described in the module docs keeps inside the buffer;
    // an eight-byte replacement store sits below that same bound. Only whole
    // input bytes are counted into the length, and the loop ends exactly at
    // `len`, so `out` stays UTF-8: every byte between replacements is copied
    // verbatim and every replacement is ASCII.
    unsafe {
        let vec = out.as_mut_vec();
        vec.reserve(len + 16);
        let start = vec.len();
        let mut at = start;
        let mut dst = vec.as_mut_ptr();
        let mut capacity = vec.capacity();
        let classifier = Classifier::new(tables);
        let mut i = 0;
        while i < len {
            let rest = len - i;
            let (v, mask) = if rest >= 16 {
                classifier.load(src.add(i))
            } else {
                classifier.load_tail(src.add(len - 16), SHIFT_DOWN.as_ptr().add(16 - rest))
            };
            Classifier::store(dst.add(at), v);
            if mask == 0 {
                let step = rest.min(16);
                at += step;
                i += step;
                continue;
            }
            let lane = Classifier::first_lane(mask);
            if SCHEME && starts_scheme(bytes, i + lane) {
                vec.set_len(start);
                return false;
            }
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
        vec.set_len(at);
    }
    true
}

/// Whether the flagged byte at `at` begins `://`.
#[inline]
pub(super) fn starts_scheme(bytes: &[u8], at: usize) -> bool {
    bytes[at] == b':' && bytes.get(at + 1..at + 3) == Some(b"//")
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
        // SAFETY: the caller guarantees 16 readable bytes at `p`.
        unsafe { self.classify(std::arch::aarch64::vld1q_u8(p)) }
    }

    /// [`Self::load`] of sixteen bytes at `p`, shuffled by the sixteen
    /// indices at `shift`.
    #[inline]
    unsafe fn load_tail(
        &self,
        p: *const u8,
        shift: *const u8,
    ) -> (std::arch::aarch64::uint8x16_t, u64) {
        use std::arch::aarch64::*;
        // SAFETY: the caller guarantees 16 readable bytes at both pointers.
        unsafe { self.classify(vqtbl1q_u8(vld1q_u8(p), vld1q_u8(shift))) }
    }

    #[inline]
    fn classify(&self, v: std::arch::aarch64::uint8x16_t) -> (std::arch::aarch64::uint8x16_t, u64) {
        use std::arch::aarch64::*;
        // SAFETY: NEON is part of the aarch64 baseline.
        unsafe {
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
        // SAFETY: the caller guarantees 16 readable bytes at `p`.
        unsafe { self.classify(std::arch::x86_64::_mm_loadu_si128(p.cast())) }
    }

    /// [`Self::load`] of sixteen bytes at `p`, shuffled by the sixteen
    /// indices at `shift`.
    #[inline]
    #[target_feature(enable = "ssse3")]
    unsafe fn load_tail(
        &self,
        p: *const u8,
        shift: *const u8,
    ) -> (std::arch::x86_64::__m128i, u64) {
        use std::arch::x86_64::*;
        // SAFETY: the caller guarantees 16 readable bytes at both pointers.
        unsafe {
            self.classify(_mm_shuffle_epi8(
                _mm_loadu_si128(p.cast()),
                _mm_loadu_si128(shift.cast()),
            ))
        }
    }

    #[inline]
    #[target_feature(enable = "ssse3")]
    fn classify(&self, v: std::arch::x86_64::__m128i) -> (std::arch::x86_64::__m128i, u64) {
        use std::arch::x86_64::*;
        let nibble = _mm_set1_epi8(0x0F);
        let lo = _mm_shuffle_epi8(self.low, _mm_and_si128(v, nibble));
        let hi = _mm_shuffle_epi8(self.high, _mm_and_si128(_mm_srli_epi16(v, 4), nibble));
        let clean = _mm_movemask_epi8(_mm_cmpeq_epi8(_mm_and_si128(lo, hi), _mm_setzero_si128()));
        (v, u64::from((!clean & 0xFFFF).cast_unsigned()))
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
