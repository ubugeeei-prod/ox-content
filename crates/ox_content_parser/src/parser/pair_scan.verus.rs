//! `pair_scan.rs`: `vector::scan` stays inside `bytes`, checked by Verus.
//!
//! The aarch64 (lines 67-107) and x86-64 (117-155) bodies share their index
//! arithmetic; they differ only in how a lane mask is narrowed (four bits
//! per lane after `vshrn`, one after `movemask`), which [`pairs`] leaves
//! open. Each `pairs(at)` closure call loads sixteen bytes at `at` and at
//! `at + 1`, so its `requires` is `at + 17 <= len`. Verus also rejects any
//! `usize` operation that could wrap.
//!
//! Trusted: the bodies of [`pairs`] (the two loads, compares and AND) and
//! [`first_lane`] (`trailing_zeros` scaled to a lane index).
//!
//! Checked with `verus --crate-type=lib --crate-name pair_scan_verus
//! pair_scan.verus.rs`.

use vstd::prelude::*;

verus! {

/// `pairs(at)`: the lanes `k` where `bytes[at + k] == first` and
/// `bytes[at + k + 1] == second`, as a mask. Trusted; it stands for the two
/// unaligned 16-byte loads at `at` and `at + 1`.
#[verifier::external_body]
fn pairs(bytes: &[u8], at: usize, first: u8, second: u8) -> (mask: u64)
    requires
        at + 17 <= bytes.len(),
{
    0
}

/// `trailing_zeros` of a nonzero lane mask, as a lane index. Trusted.
#[verifier::external_body]
fn first_lane(mask: u64) -> (lane: usize)
    requires
        mask != 0,
    ensures
        lane < 16,
{
    0
}

/// `vector::scan(bytes, first, second)`. No slice exceeds `isize::MAX`.
#[verifier::loop_isolation(false)]
fn scan(bytes: &[u8], first: u8, second: u8) -> (r: (Option<usize>, usize))
    requires
        bytes.len() <= isize::MAX,
    ensures
        r.1 <= bytes.len(),
{
    let len = bytes.len();
    let mut i: usize = 0;
    while i + 65 <= len
        invariant
            i <= len,
        decreases len - i,
    {
        let m0 = pairs(bytes, i, first, second);
        let m1 = pairs(bytes, i + 16, first, second);
        let m2 = pairs(bytes, i + 32, first, second);
        let m3 = pairs(bytes, i + 48, first, second);
        if m0 | m1 | m2 | m3 != 0 {
            if m0 != 0 {
                return (Some(i + first_lane(m0)), i);
            }
            if m1 != 0 {
                return (Some(i + 16 + first_lane(m1)), i);
            }
            if m2 != 0 {
                return (Some(i + 32 + first_lane(m2)), i);
            }
            if m3 != 0 {
                return (Some(i + 48 + first_lane(m3)), i);
            }
        }
        i += 64;
    }
    while i + 17 <= len
        invariant
            i <= len,
        decreases len - i,
    {
        let mask = pairs(bytes, i, first, second);
        if mask != 0 {
            return (Some(i + first_lane(mask)), i);
        }
        i += 16;
    }
    (None, i)
}

} // verus!
