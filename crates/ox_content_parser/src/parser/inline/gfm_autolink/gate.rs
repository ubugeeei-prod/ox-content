//! The block-level pre-flight for the GFM autolink post-pass.
//!
//! Every block's inline content goes through this test, so it is the part
//! of the autolink pass that prose pays for. It used to be three searches —
//! `memchr` for `@`, then a `memmem` finder each for `www.` and `://` — and
//! because a finder verifies every occurrence of its two rarest needle bytes
//! (`w` and `.` for `www.`), it cost about three instructions per content
//! byte on prose, more than the inline marker scan itself.
//!
//! The vector path instead loads each sixteen bytes twice, one byte apart,
//! so lane `k` of the two vectors holds the pair starting at `k`. Every
//! needle starts with something ordinary prose rarely holds — `@`, `ww`,
//! `:/` — and those three tests take eleven vector instructions per sixteen
//! bytes, with one branch per sixty-four. Only a lane that passes is
//! settled by the exact test, which reads past it as far as the needle
//! needs.
//!
//! Every lane either passes or is ruled out by its own bytes, so a step can
//! overlap one already taken: the last step of a content ends exactly at
//! its end instead of falling back to a byte loop.

use super::AutolinkScan;
use super::scan::scheme_is_markdown_destination;

/// Cheap pre-flight over a block's raw inline content: can the autolink
/// pass possibly rewrite anything here, and if so does it need the `www.`
/// search at all?
///
/// Every candidate needs `://` (scheme), `@` (email), or `www.` — and none
/// of those bytes are inline-special, so if they appear in the parsed text
/// nodes they appear verbatim in `content` too. `&` used to keep the pass
/// on for entity-decoded needles, but that made every Rust-doc paragraph
/// containing `` `&str` `` pay the coalesce + rewrite walk. GFM spec
/// examples always include a verbatim `www.` / `://` / `@` alongside `&`
/// in a URL.
///
/// `://` inside a markdown destination (`](https://…)`) cannot become a
/// GFM autolink — the inline parser already turned it into a Link — so it
/// does not keep the pass on.
pub(in crate::parser::inline) fn may_contain_autolink(content: &str) -> Option<AutolinkScan> {
    let mut bare_scheme = false;
    if has_email_or_www(content.as_bytes(), &mut bare_scheme) {
        Some(AutolinkScan { may_have_www: true })
    } else {
        bare_scheme.then_some(AutolinkScan { may_have_www: false })
    }
}

/// Whether a walk over inline content keeps bare URLs whole for the
/// autolink pass, and what the pre-flight already found if it ran.
#[derive(Clone, Copy)]
pub(in crate::parser::inline) enum BareUrls {
    /// Not autolinked: link text, image alt text, and the like.
    Off,
    /// Autolinked; the pre-flight runs on demand.
    Unscanned,
    /// Autolinked; the block's pre-flight result.
    Scanned(Option<AutolinkScan>),
}

impl BareUrls {
    /// The gate for a block's whole inline content. The pre-flight runs
    /// here, once, for both the delimiter guard inside the walk and the
    /// post-pass after it.
    pub(in crate::parser::inline) fn for_block(autolinks: bool, content: &str) -> Self {
        if autolinks { Self::Scanned(may_contain_autolink(content)) } else { Self::Off }
    }

    pub(in crate::parser::inline) const fn is_on(self) -> bool {
        !matches!(self, Self::Off)
    }

    /// The pre-flight for `content`, which this gate was made for.
    pub(in crate::parser::inline) fn scan(self, content: &str) -> Option<AutolinkScan> {
        match self {
            Self::Off => None,
            Self::Unscanned => may_contain_autolink(content),
            Self::Scanned(scan) => scan,
        }
    }
}

/// Whether `bytes` holds `@` or `www.`; sets `bare_scheme` when it holds a
/// `://` that is not a Markdown link destination.
#[inline]
fn has_email_or_www(bytes: &[u8], bare_scheme: &mut bool) -> bool {
    #[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
    if bytes.len() > 16 {
        // Most blocks hold no candidate at all; answer them without the
        // exact scan's per-lane bookkeeping.
        // SAFETY: the length is checked above.
        #[allow(unsafe_code)]
        if !unsafe { any_pair::any_pair(bytes) } {
            return false;
        }
        return exact_vector(bytes, bare_scheme);
    }
    if (9..=16).contains(&bytes.len()) && !any_pair::any_pair_word(bytes) {
        return false;
    }
    check_starts(bytes, 0, bytes.len(), bare_scheme)
}

/// The exact scan for content the fast path found a candidate in. Kept out
/// of line so the no-candidate path stays a small leaf function.
#[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
#[cold]
#[inline(never)]
fn exact_vector(bytes: &[u8], bare_scheme: &mut bool) -> bool {
    #[cfg(target_arch = "aarch64")]
    // SAFETY: callers pass more than 16 bytes.
    #[allow(unsafe_code)]
    return unsafe { scan_vector::<vector::Neon>(bytes, bare_scheme) };
    #[cfg(target_arch = "x86_64")]
    return vector::scan(bytes, bare_scheme);
}

/// The exact test for every needle starting in `from..to`.
fn check_starts(bytes: &[u8], from: usize, to: usize, bare_scheme: &mut bool) -> bool {
    (from..to).any(|at| check_at(bytes, at, bare_scheme))
}

/// The exact test for a needle starting at `at`, reading as far past it as
/// the needle needs: true for `@` and `www.`, and a bare `://` is recorded.
#[inline]
fn check_at(bytes: &[u8], at: usize, bare_scheme: &mut bool) -> bool {
    match bytes[at] {
        b'@' => true,
        b'w' => bytes[at..].starts_with(b"www."),
        b':' => {
            if !*bare_scheme && bytes[at..].starts_with(b"://") {
                *bare_scheme = !scheme_is_markdown_destination(bytes, at);
            }
            false
        }
        _ => false,
    }
}

/// One vector width of the pair test.
#[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
#[allow(unsafe_code)]
trait Pairs {
    /// Needle starts one step covers. A step reads one byte past them, for
    /// the second byte of a pair.
    const STEP: usize;
    /// Mask bits per lane, and the lowest bit of each lane.
    const LANE_BITS: u32;
    const LANE_LOW_BITS: u64;

    /// Lanes where a needle may start — `@`, `ww` or `:/` begins there —
    /// as [`Self::LANE_BITS`] bits per lane.
    ///
    /// # Safety
    ///
    /// `p` must have `STEP + 1` readable bytes, and the CPU must support
    /// the instructions the implementation uses.
    unsafe fn pairs(p: *const u8) -> u64;
}

/// [`check_at`] for each lane flagged in `mask`, a [`Pairs::pairs`] mask
/// of the step at `base`.
#[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
#[inline]
fn check_lanes<P: Pairs>(bytes: &[u8], base: usize, mask: u64, bare_scheme: &mut bool) -> bool {
    let mut lanes = mask & P::LANE_LOW_BITS;
    while lanes != 0 {
        let at = base + (lanes.trailing_zeros() / P::LANE_BITS) as usize;
        if check_at(bytes, at, bare_scheme) {
            return true;
        }
        lanes &= lanes - 1;
    }
    false
}

/// The vector form of [`check_starts`] over all of `bytes`.
///
/// # Safety
///
/// `bytes` must be longer than one step, and the CPU must support `P`.
#[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
#[allow(unsafe_code, clippy::inline_always)]
#[inline(always)]
unsafe fn scan_vector<P: Pairs>(bytes: &[u8], bare: &mut bool) -> bool {
    let step = P::STEP;
    let len = bytes.len();
    let p = bytes.as_ptr();
    let mut i = 0;
    // SAFETY: `pairs` at `i` reads `[i, i + step + 1)`; every call below
    // keeps that inside `len`, and `len > step` makes `len - step - 1` valid.
    unsafe {
        while i + 4 * step < len {
            let m = [0, 1, 2, 3].map(|k| P::pairs(p.add(i + k * step)));
            if m[0] | m[1] | m[2] | m[3] != 0
                && (0..4).any(|k| check_lanes::<P>(bytes, i + k * step, m[k], bare))
            {
                return true;
            }
            i += 4 * step;
        }
        if i + 2 * step < len {
            let (low, high) = (P::pairs(p.add(i)), P::pairs(p.add(i + step)));
            if low | high != 0
                && (check_lanes::<P>(bytes, i, low, bare)
                    || check_lanes::<P>(bytes, i + step, high, bare))
            {
                return true;
            }
            i += 2 * step;
        }
        if i + step < len {
            if check_lanes::<P>(bytes, i, P::pairs(p.add(i)), bare) {
                return true;
            }
            i += step;
        }
        // The last step overlaps ground already covered; its lanes below `i`
        // are dropped. It covers every start but the final byte, which can
        // only be an `@`.
        let base = len - step - 1;
        if i < len - 1 {
            let fresh = u64::MAX << ((i - base) as u32 * P::LANE_BITS);
            if check_lanes::<P>(bytes, base, P::pairs(p.add(base)) & fresh, bare) {
                return true;
            }
        }
    }
    bytes[len - 1] == b'@'
}

#[cfg(target_arch = "aarch64")]
#[allow(unsafe_code)]
mod vector {
    use std::arch::aarch64::*;

    use super::Pairs;

    pub(super) struct Neon;

    impl Pairs for Neon {
        const STEP: usize = 16;
        const LANE_BITS: u32 = 4;
        const LANE_LOW_BITS: u64 = 0x1111_1111_1111_1111;

        #[inline]
        unsafe fn pairs(p: *const u8) -> u64 {
            // SAFETY: guaranteed by the caller; NEON is part of the aarch64
            // baseline.
            unsafe {
                let hit = super::any_pair::pair_lanes(p);
                vget_lane_u64(vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(hit), 4)), 0)
            }
        }
    }
}

#[cfg(target_arch = "x86_64")]
#[allow(unsafe_code)]
mod vector {
    use std::arch::x86_64::*;

    use super::{Pairs, scan_vector};

    pub(super) struct Sse2;
    pub(super) struct Avx2;

    /// [`super::scan_vector`] at the widest step the CPU supports.
    pub(super) fn scan(bytes: &[u8], bare: &mut bool) -> bool {
        if bytes.len() > Avx2::STEP && std::arch::is_x86_feature_detected!("avx2") {
            // SAFETY: the length and AVX2 support are checked above.
            unsafe { scan_avx2(bytes, bare) }
        } else {
            // SAFETY: the caller checked the length; SSE2 is part of the
            // x86-64 baseline.
            unsafe { scan_vector::<Sse2>(bytes, bare) }
        }
    }

    /// # Safety
    ///
    /// The CPU must support AVX2 and `bytes` must be longer than 32 bytes.
    #[target_feature(enable = "avx2")]
    unsafe fn scan_avx2(bytes: &[u8], bare: &mut bool) -> bool {
        // SAFETY: forwarded from the caller.
        unsafe { scan_vector::<Avx2>(bytes, bare) }
    }

    impl Pairs for Sse2 {
        const STEP: usize = 16;
        const LANE_BITS: u32 = 1;
        const LANE_LOW_BITS: u64 = 0xFFFF;

        #[inline]
        unsafe fn pairs(p: *const u8) -> u64 {
            // SAFETY: guaranteed by the caller.
            unsafe {
                let hit = super::any_pair::pair_lanes(p);
                u64::from(_mm_movemask_epi8(hit).cast_unsigned())
            }
        }
    }

    impl Pairs for Avx2 {
        const STEP: usize = 32;
        const LANE_BITS: u32 = 1;
        const LANE_LOW_BITS: u64 = 0xFFFF_FFFF;

        #[inline]
        unsafe fn pairs(p: *const u8) -> u64 {
            // SAFETY: guaranteed by the caller, including AVX2 support.
            unsafe { pairs_avx2(p) }
        }
    }

    #[inline]
    #[target_feature(enable = "avx2")]
    unsafe fn pairs_avx2(p: *const u8) -> u64 {
        let eq = |v: __m256i, b: u8| _mm256_cmpeq_epi8(v, _mm256_set1_epi8(b.cast_signed()));
        // SAFETY: the caller guarantees 33 readable bytes at `p`.
        let (a, b) = unsafe { (_mm256_loadu_si256(p.cast()), _mm256_loadu_si256(p.add(1).cast())) };
        let ww = _mm256_and_si256(eq(a, b'w'), eq(b, b'w'));
        let colon = _mm256_and_si256(eq(a, b':'), eq(b, b'/'));
        let hit = _mm256_or_si256(eq(a, b'@'), _mm256_or_si256(ww, colon));
        u64::from(_mm256_movemask_epi8(hit).cast_unsigned())
    }
}

mod any_pair;
#[cfg(kani)]
mod kani_proofs;

#[cfg(test)]
mod tests;
