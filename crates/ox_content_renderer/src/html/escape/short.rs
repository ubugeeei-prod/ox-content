//! Escaping strings shorter than one vector, eight bytes at a time.
//!
//! Most text nodes are short: in the bundled corpora half of them are under
//! sixteen bytes. They used to be scanned with the word test and then
//! copied run by run, with a capacity check per run. This is the
//! vector path's store-then-advance loop on a 64-bit word instead: each
//! word is written to the output whole, and the length moves past the
//! clean bytes only, so a clean string costs one load, one test and one
//! store per eight bytes.
//!
//! A string this short cannot be read eight bytes at a time without
//! reading past its end, so the last word is assembled from overlapping
//! reads that stay inside it, with zeros above the bytes that are left.
//! Zero is never flagged and cannot borrow into a higher lane, so the
//! word test's lowest set bit still names the first flagged byte.

use super::fused::{Padded, starts_scheme};

/// Escapes `s` into `out` with the word test `mask_of`, whose lowest set
/// bit marks the first flagged byte of a little-endian word. With `SCHEME`
/// it stops at the first `://` the way [`super::fused::escape_vector`]
/// does.
#[allow(unsafe_code)]
#[inline]
pub(super) fn escape_short<const SCHEME: bool>(
    out: &mut String,
    s: &str,
    mask_of: impl Fn(u64) -> u64,
    padded: &[Padded; 256],
) -> bool {
    let bytes = s.as_bytes();
    let len = bytes.len();
    if len == 0 {
        return true;
    }
    // SAFETY: every store writes eight bytes at `at`, and the loop keeps
    // `capacity - at >= len - i + 8`: a clean step consumes as many input
    // bytes as it keeps, and a replacement grows the output by at most five
    // more, after which the bound is re-checked. Only whole input bytes are
    // counted into the length and the loop ends exactly at `len`, so `out`
    // stays UTF-8: bytes between replacements are copied verbatim and every
    // replacement is ASCII.
    unsafe {
        let vec = out.as_mut_vec();
        vec.reserve(len + 8);
        let start = vec.len();
        let mut at = start;
        let mut dst = vec.as_mut_ptr();
        let mut capacity = vec.capacity();
        let mut i = 0;
        while i < len {
            let word = load_word(bytes, i);
            std::ptr::write_unaligned(dst.add(at).cast::<[u8; 8]>(), word.to_le_bytes());
            let mask = mask_of(word);
            if mask == 0 {
                let step = (len - i).min(8);
                at += step;
                i += step;
                continue;
            }
            let lane = (mask.trailing_zeros() / 8) as usize;
            if SCHEME && starts_scheme(bytes, i + lane) {
                vec.set_len(start);
                return false;
            }
            at += lane;
            let replacement = &padded[bytes[i + lane] as usize];
            std::ptr::write_unaligned(dst.add(at).cast::<[u8; 8]>(), replacement.bytes);
            at += replacement.len as usize;
            i += lane + 1;
            if capacity - at < len - i + 8 {
                vec.set_len(at);
                vec.reserve(len - i + 8);
                dst = vec.as_mut_ptr();
                capacity = vec.capacity();
            }
        }
        vec.set_len(at);
    }
    true
}

/// The bytes of `bytes[i..]`, at most eight, as a little-endian word with
/// zeros above them. Never reads outside `bytes`.
///
/// Forced inline: left to itself LLVM kept this as a call, and the call
/// was a third of the time spent escaping short strings.
#[allow(clippy::inline_always)]
#[inline(always)]
fn load_word(bytes: &[u8], i: usize) -> u64 {
    let len = bytes.len();
    let rest = len - i;
    if rest >= 8 {
        return u64::from_le_bytes(read::<8>(bytes, i));
    }
    if len >= 8 {
        // The last eight bytes, shifted down past the ones already done.
        return u64::from_le_bytes(read::<8>(bytes, len - 8)) >> ((8 - rest) * 8);
    }
    if rest >= 4 {
        // Two four-byte reads that overlap in the middle; the overlap holds
        // the same bytes in both, so OR-ing them is exact.
        let low = u64::from(u32::from_le_bytes(read::<4>(bytes, i)));
        let high = u64::from(u32::from_le_bytes(read::<4>(bytes, len - 4)));
        return low | (high << ((rest - 4) * 8));
    }
    // One to three bytes: first, middle and last cover all of them.
    let byte = |at: usize| u64::from(bytes[at]);
    byte(i) | (byte(i + rest / 2) << (rest / 2 * 8)) | (byte(len - 1) << ((rest - 1) * 8))
}

#[inline]
fn read<const N: usize>(bytes: &[u8], at: usize) -> [u8; N] {
    let mut chunk = [0; N];
    chunk.copy_from_slice(&bytes[at..at + N]);
    chunk
}
