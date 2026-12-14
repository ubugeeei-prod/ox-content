//! `gfm_autolink/gate.rs`: the exact pair scan stays inside `bytes` and only
//! runs AVX2 on CPUs that have it, checked by Verus.
//!
//! `scan_vector::<P>` (lines 185-230) is written once over the step width
//! `step` and mask bits per lane `lane_bits`, restricted to the three
//! `Pairs` impls: `Neon` (16, 4), `Sse2` (16, 1) and `Avx2` (32, 1). Each
//! `P::pairs(p.add(at))` is [`pairs`], whose `requires` is the trait's
//! `# Safety` contract: `step + 1` readable bytes at `at`, and AVX2 for the
//! 32-byte step. The callers `has_email_or_www` (86-102), `exact_vector`
//! (109-116) and the x86-64 `vector::scan` (269-278) are modelled too, so
//! the `len > step` precondition is checked where it is established.
//!
//! Verus also rejects any `usize` operation that could wrap and any shift
//! past the operand width, which covers `u64::MAX << ((i - base) * bits)`.
//!
//! Trusted: the bodies of the `external_body` stubs (the vector pair test,
//! `any_pair`'s answer and feature detection). `check_lanes` and the final
//! `bytes[len - 1]` index with bounds checks and are not modelled.
//!
//! Checked with `verus --crate-type=lib --crate-name gate_verus
//! gate.verus.rs`.

use vstd::prelude::*;

verus! {

pub uninterp spec fn has_avx2() -> bool;

/// `is_x86_feature_detected!("avx2")`. Trusted.
#[verifier::external_body]
fn detected_avx2() -> (b: bool)
    ensures
        b == has_avx2(),
{
    false
}

/// The step widths and lane encodings of the three `Pairs` impls.
pub open spec fn valid_pairs(step: usize, lane_bits: u32) -> bool {
    (step == 16 && lane_bits == 4) || (step == 16 && lane_bits == 1) || (step == 32
        && lane_bits == 1)
}

/// `P::pairs(bytes.as_ptr().add(at))`: reads `[at, at + step + 1)`.
/// Trusted; it stands for the two unaligned loads one byte apart.
#[verifier::external_body]
fn pairs(bytes: &[u8], at: usize, step: usize) -> (mask: u64)
    requires
        at + step + 1 <= bytes.len(),
        step == 32 ==> has_avx2(),
{
    0
}

/// `check_lanes::<P>`: safe code, any answer.
#[verifier::external_body]
fn check_lanes(bytes: &[u8], base: usize, mask: u64) -> bool {
    false
}

/// `any_pair::any_pair(bytes)`, whose own model is `any_pair.verus.rs`; its
/// `# Safety` contract is `len > 16`.
#[verifier::external_body]
fn any_pair(bytes: &[u8]) -> bool
    requires
        bytes.len() > 16,
{
    true
}

/// `scan_vector::<P>(bytes, bare)`.
#[verifier::loop_isolation(false)]
fn scan_vector(bytes: &[u8], step: usize, lane_bits: u32) -> bool
    requires
        valid_pairs(step, lane_bits),
        bytes.len() > step,
        bytes.len() <= isize::MAX,
        step == 32 ==> has_avx2(),
{
    let len = bytes.len();
    let mut i: usize = 0;
    while i + 4 * step < len
        invariant
            i <= len,
        decreases len - i,
    {
        let m0 = pairs(bytes, i, step);
        let m1 = pairs(bytes, i + step, step);
        let m2 = pairs(bytes, i + 2 * step, step);
        let m3 = pairs(bytes, i + 3 * step, step);
        if m0 | m1 | m2 | m3 != 0 && (check_lanes(bytes, i, m0) || check_lanes(
            bytes,
            i + step,
            m1,
        ) || check_lanes(bytes, i + 2 * step, m2) || check_lanes(bytes, i + 3 * step, m3)) {
            return true;
        }
        i += 4 * step;
    }
    if i + 2 * step < len {
        let low = pairs(bytes, i, step);
        let high = pairs(bytes, i + step, step);
        if low | high != 0 && (check_lanes(bytes, i, low) || check_lanes(bytes, i + step, high)) {
            return true;
        }
        i += 2 * step;
    }
    if i + step < len {
        if check_lanes(bytes, i, pairs(bytes, i, step)) {
            return true;
        }
        i += step;
    }
    let base = len - step - 1;
    if i < len - 1 {
        let fresh = u64::MAX << ((i - base) as u32 * lane_bits);
        if check_lanes(bytes, base, pairs(bytes, base, step) & fresh) {
            return true;
        }
    }
    // `bytes[len - 1] == b'@'`, bounds-checked.
    false
}

/// `has_email_or_www` with the aarch64 `exact_vector` (`Neon`).
fn has_email_or_www_neon(bytes: &[u8]) -> bool
    requires
        bytes.len() <= isize::MAX,
{
    if bytes.len() > 16 {
        if !any_pair(bytes) {
            return false;
        }
        return scan_vector(bytes, 16, 4);
    }
    // `any_pair_word` and `check_starts`: safe code.
    false
}

/// `has_email_or_www` with the x86-64 `exact_vector` (`vector::scan`).
fn has_email_or_www_x86(bytes: &[u8]) -> bool
    requires
        bytes.len() <= isize::MAX,
{
    if bytes.len() > 16 {
        if !any_pair(bytes) {
            return false;
        }
        return vector_scan_x86(bytes);
    }
    false
}

/// The x86-64 `vector::scan`: AVX2 only past 32 bytes and when detected.
fn vector_scan_x86(bytes: &[u8]) -> bool
    requires
        bytes.len() > 16,
        bytes.len() <= isize::MAX,
{
    if bytes.len() > 32 && detected_avx2() {
        scan_vector(bytes, 32, 1)
    } else {
        scan_vector(bytes, 16, 1)
    }
}

} // verus!
