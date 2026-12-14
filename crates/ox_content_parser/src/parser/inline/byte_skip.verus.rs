//! `byte_skip.rs`: `vector::next` stays inside `bytes`, checked by Verus.
//!
//! `next_in` (lines 60-69) and `vector::next` for aarch64 (101-124) and
//! x86-64 (155-179). Both `next` bodies share their index arithmetic; only
//! the tail mask differs: `u64::MAX << ((i - base) * 4)` on aarch64 and
//! `u32::MAX << (i - base)` on x86-64. Both are computed below, so both
//! shift amounts are checked. Each 16-byte load is [`load16`], whose
//! `requires` is the load's only obligation. Verus also rejects any `usize`
//! operation that could wrap and any shift past the operand width.
//!
//! Trusted: the body of [`load16`] (the load plus the lane compares).
//!
//! Precondition: `next_in` checks only `limit >= 16` at run time. Its
//! `debug_assert!(from <= limit && limit <= bytes.len())` is a `requires`
//! here, and it is what keeps the tail load at `limit - 16` inside `bytes`.
//! The callers establish it: `bracket_match.rs` passes `cursor < limit =
//! min(give_up, len)` or `cursor < len` with `limit = len`, and
//! `link_target.rs` passes `j < len` with `limit = len`. A safe caller
//! passing `limit > bytes.len()` would read out of bounds in release builds.
//!
//! Checked with `verus --crate-type=lib --crate-name byte_skip_verus
//! byte_skip.verus.rs`.

use vstd::prelude::*;

verus! {

/// `mask::<BRACKETS>(vld1q_u8(p.add(at)))` (or `_mm_loadu_si128`): the
/// lowest flagged lane. Trusted; it stands for the 16-byte load.
#[verifier::external_body]
fn load16(bytes: &[u8], at: usize) -> (lane: Option<usize>)
    requires
        at + 16 <= bytes.len(),
    ensures
        lane matches Some(l) ==> l < 16,
{
    None
}

/// `next_in::<BRACKETS>(bytes, from, limit)`.
fn next_in(bytes: &[u8], from: usize, limit: usize) -> usize
    requires
        from <= limit,
        limit <= bytes.len(),
        bytes.len() <= isize::MAX,
{
    if limit >= 16 && limit - from >= 8 {
        return next(bytes, from, limit);
    }
    // `scalar`: a bounds-checked slice walk, `bytes[from..limit]`.
    limit
}

/// `vector::next::<BRACKETS>(bytes, from, limit)`.
#[verifier::loop_isolation(false)]
fn next(bytes: &[u8], from: usize, limit: usize) -> usize
    requires
        limit >= 16,
        from <= limit,
        limit <= bytes.len(),
        bytes.len() <= isize::MAX,
{
    let mut i = from;
    while i + 16 <= limit
        invariant
            i <= limit,
        decreases limit - i,
    {
        if let Some(lane) = load16(bytes, i) {
            return i + lane;
        }
        i += 16;
    }
    if i < limit {
        let base = limit - 16;
        let keep_neon: u64 = u64::MAX << (((i - base) * 4) as u64);
        let keep_sse2: u32 = u32::MAX << ((i - base) as u32);
        if let Some(lane) = load16(bytes, base) {
            if keep_neon != 0 && keep_sse2 != 0 {
                return base + lane;
            }
        }
    }
    limit
}

} // verus!
