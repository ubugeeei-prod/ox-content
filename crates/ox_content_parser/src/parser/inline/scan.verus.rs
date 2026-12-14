//! `inline/scan.rs`: the vector marker scans stay inside `bytes` and only
//! run on CPUs that have their instructions, checked by Verus.
//!
//! `next_special_neon` (lines 87-140), `next_special_ssse3` (153-203),
//! `next_special_avx2` (217-250) and the x86-64 `next_inline_special`
//! dispatch (260-279), with each vector load replaced by [`load16`] /
//! [`load32`] and each nibble-table load by [`load_table`]; their `requires`
//! are the loads' only obligations. Verus also rejects any `usize` operation
//! that could wrap and any shift past the operand width.
//!
//! CPU features are ghost state: [`has_ssse3`] and [`has_avx2`] are
//! uninterpreted, the `#[target_feature]` functions require them, and only
//! [`detected_avx2`] / [`detected_ssse3`] (`is_x86_feature_detected!`) can
//! establish them. So the dispatch type-checks only if every call of an
//! AVX2 or SSSE3 function is guarded by its detection.
//!
//! Trusted: the bodies of the `external_body` stubs (loads, classifier and
//! feature detection).
//!
//! Precondition: `from <= bytes.len()`, which `marker_scan.rs` keeps (it
//! slices `bytes[at..]` with the same offsets); without it `i + 32` could
//! wrap in release builds.
//!
//! Checked with `verus --crate-type=lib --crate-name scan_verus
//! scan.verus.rs`.

use vstd::prelude::*;

verus! {

/// Whether the CPU running this code supports SSSE3 / AVX2.
pub uninterp spec fn has_ssse3() -> bool;

pub uninterp spec fn has_avx2() -> bool;

/// `is_x86_feature_detected!("avx2")`. Trusted.
#[verifier::external_body]
fn detected_avx2() -> (b: bool)
    ensures
        b == has_avx2(),
{
    false
}

/// `is_x86_feature_detected!("ssse3")`. Trusted.
#[verifier::external_body]
fn detected_ssse3() -> (b: bool)
    ensures
        b == has_ssse3(),
{
    false
}

/// `vld1q_u8(LOW_NIBBLE.as_ptr())` and friends: a 16-byte load of a table.
#[verifier::external_body]
fn load_table(table: &[u8]) -> (v: u128)
    requires
        16 <= table.len(),
{
    0
}

/// `classify(load(bytes.as_ptr().add(at)))` on 16 bytes: the lowest flagged
/// lane. Trusted; it stands for the load and the nibble classifier.
#[verifier::external_body]
fn load16(bytes: &[u8], at: usize) -> (lane: Option<usize>)
    requires
        at + 16 <= bytes.len(),
    ensures
        lane matches Some(l) ==> l < 16,
{
    None
}

/// The same on 32 bytes, for AVX2, which only an AVX2 CPU may run.
#[verifier::external_body]
fn load32(bytes: &[u8], at: usize) -> (lane: Option<usize>)
    requires
        at + 32 <= bytes.len(),
        has_avx2(),
    ensures
        lane matches Some(l) ==> l < 32,
{
    None
}

/// `next_special_neon`, and the SSSE3 body, which has the same shape: the
/// tail mask is `u64::MAX << ((i - base) * 4)` on NEON and
/// `u32::MAX << (i - base)` on SSSE3, and both are checked here. The SSSE3
/// feature requirement is checked where [`next_special_ssse3`] is entered.
#[verifier::loop_isolation(false)]
fn next_special_16(bytes: &[u8], from: usize, low: &[u8], high: &[u8]) -> usize
    requires
        from <= bytes.len(),
        bytes.len() <= isize::MAX,
        low.len() == 16,
        high.len() == 16,
{
    let end = bytes.len();
    let mut i = from;
    let _low = load_table(low);
    let _high = load_table(high);
    while i + 32 <= end
        invariant
            i <= end,
        decreases end - i,
    {
        if let Some(lane) = load16(bytes, i) {
            return i + lane;
        }
        if let Some(lane) = load16(bytes, i + 16) {
            return i + 16 + lane;
        }
        i += 32;
    }
    while i + 16 <= end
        invariant
            i <= end,
        decreases end - i,
    {
        if let Some(lane) = load16(bytes, i) {
            return i + lane;
        }
        i += 16;
    }
    if i < end && end >= 16 {
        let base = end - 16;
        let keep_neon: u64 = u64::MAX << (((i - base) * 4) as u64);
        let keep_ssse3: u32 = u32::MAX << ((i - base) as u32);
        if let Some(lane) = load16(bytes, base) {
            if keep_neon != 0 && keep_ssse3 != 0 {
                return base + lane;
            }
        }
        return end;
    }
    scalar(bytes, i)
}

/// `next_special_ssse3`: `#[target_feature(enable = "ssse3")]`.
fn next_special_ssse3(bytes: &[u8], from: usize, low: &[u8], high: &[u8]) -> usize
    requires
        has_ssse3(),
        from <= bytes.len(),
        bytes.len() <= isize::MAX,
        low.len() == 16,
        high.len() == 16,
{
    next_special_16(bytes, from, low, high)
}

/// `next_special_avx2`: `#[target_feature(enable = "avx2")]`.
#[verifier::loop_isolation(false)]
fn next_special_avx2(bytes: &[u8], from: usize, low: &[u8], high: &[u8]) -> usize
    requires
        has_avx2(),
        from <= bytes.len(),
        bytes.len() <= isize::MAX,
        low.len() == 16,
        high.len() == 16,
{
    let end = bytes.len();
    let mut i = from;
    let _low = load_table(low);
    let _high = load_table(high);
    while i + 32 <= end
        invariant
            i <= end,
        decreases end - i,
    {
        if let Some(lane) = load32(bytes, i) {
            return i + lane;
        }
        i += 32;
    }
    if i < end && end >= 32 {
        let base = end - 32;
        let keep: u32 = u32::MAX << ((i - base) as u32);
        if let Some(lane) = load32(bytes, base) {
            if keep != 0 {
                return base + lane;
            }
        }
        return end;
    }
    scalar(bytes, i)
}

/// The x86-64 `next_inline_special`: each `unsafe` call sits under its
/// feature detection.
fn next_inline_special(bytes: &[u8], from: usize, low: &[u8], high: &[u8]) -> usize
    requires
        from <= bytes.len(),
        bytes.len() <= isize::MAX,
        low.len() == 16,
        high.len() == 16,
{
    if detected_avx2() {
        next_special_avx2(bytes, from, low, high)
    } else if detected_ssse3() {
        next_special_ssse3(bytes, from, low, high)
    } else {
        scalar(bytes, from)
    }
}

/// `next_inline_special_scalar`: safe, bounds-checked indexing.
fn scalar(bytes: &[u8], from: usize) -> usize {
    from
}

} // verus!
