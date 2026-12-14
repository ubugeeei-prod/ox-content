//! `line_scan/x86.rs`: the SSE2 `line_end` stays inside `bytes`, checked by
//! Verus.
//!
//! `line_end` (lines 10-22), `line_end_rest` (25-35) and `line_end_sse2`
//! (38-71) are the Rust bodies with each call of the `unsafe fn
//! newline_lanes` (78-93) replaced by [`newline_lanes`], whose `requires` is
//! that function's `# Safety` contract. Verus also rejects any `usize`
//! operation that could wrap and any shift past the operand width, so
//! verifying this file covers every operation the `unsafe` blocks rely on.
//!
//! Trusted: the bodies of [`newline_lanes`] (the 16-byte `_mm_loadu_si128`)
//! and [`trailing_zeros`] (the standard method; Verus has no spec for it).
//! The mask the load returns is left open, so the proof holds for every
//! input byte.
//!
//! Checked with `verus --crate-type=lib --crate-name x86_verus x86.verus.rs`.

use vstd::prelude::*;

verus! {

/// `newline_lanes(bytes, at)`: a bit per lane holding `\n` or `\r`. The
/// body is trusted; it stands for the unaligned 16-byte load.
#[verifier::external_body]
fn newline_lanes(bytes: &[u8], at: usize) -> (mask: u32)
    requires
        at + 16 <= bytes.len(),
    ensures
        mask < 0x1_0000,
{
    0
}

/// `u32::trailing_zeros`, trusted.
#[verifier::external_body]
fn trailing_zeros(mask: u32) -> (zeros: u32)
    ensures
        zeros <= 32,
        mask != 0 ==> zeros < 32,
{
    0
}

/// `line_end(bytes, from)`: one inline probe, then the rest out of line.
/// Callers pass `from <= bytes.len()`; no slice exceeds `isize::MAX`.
fn line_end(bytes: &[u8], from: usize) -> usize
    requires
        from <= bytes.len(),
        bytes.len() <= isize::MAX,
{
    let rest = if from + 16 <= bytes.len() {
        let mask = newline_lanes(bytes, from);
        if mask != 0 {
            return from + trailing_zeros(mask) as usize;
        }
        from + 16
    } else {
        from
    };
    line_end_rest(bytes, rest)
}

fn line_end_rest(bytes: &[u8], from: usize) -> usize
    requires
        from <= bytes.len(),
        bytes.len() <= isize::MAX,
{
    if bytes.len() >= 16 {
        return line_end_sse2(bytes, from);
    }
    let mut at = from;
    while at < bytes.len() && !is_line_ending_byte(bytes[at])
        invariant
            at <= bytes.len(),
        decreases bytes.len() - at,
    {
        at += 1;
    }
    at
}

/// `line_end_sse2`: its `debug_assert!(from <= end && end >= 16)` is the
/// `requires` here, and both callers above establish it.
#[verifier::loop_isolation(false)]
fn line_end_sse2(bytes: &[u8], from: usize) -> usize
    requires
        from <= bytes.len(),
        bytes.len() >= 16,
        bytes.len() <= isize::MAX,
{
    let end = bytes.len();
    let mut at = from;
    while at + 32 <= end
        invariant
            at <= end,
        decreases end - at,
    {
        let mask = newline_lanes(bytes, at) | (newline_lanes(bytes, at + 16) << 16u32);
        if mask != 0 {
            return at + trailing_zeros(mask) as usize;
        }
        at += 32;
    }
    if at + 16 <= end {
        let mask = newline_lanes(bytes, at);
        if mask != 0 {
            return at + trailing_zeros(mask) as usize;
        }
        at += 16;
    }
    if at < end {
        let base = end - 16;
        let mask = newline_lanes(bytes, base) & (u32::MAX << ((at - base) as u32));
        if mask != 0 {
            return base + trailing_zeros(mask) as usize;
        }
        return end;
    }
    at
}

fn is_line_ending_byte(byte: u8) -> bool {
    byte == 10 || byte == 13
}

} // verus!
