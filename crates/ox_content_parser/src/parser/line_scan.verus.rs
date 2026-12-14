//! `line_scan.rs`: `line_end_neon` stays inside `bytes`, checked by Verus.
//!
//! The function body is the Rust one with each NEON load replaced by
//! [`load16`], whose `requires` is the load's only obligation. Verus also
//! rejects any `usize` operation that could wrap and any shift of 64 or more,
//! so verifying this file covers every operation the `unsafe` block relies
//! on. What the compare finds is left open: [`load16`] may report any lane.
//!
//! Checked with `verus --crate-type=lib line_scan.verus.rs`.

use vstd::prelude::*;

verus! {

/// `classify(vld1q_u8(bytes.as_ptr().add(at)))`: the lowest lane holding
/// `\n` or `\r`. The body is trusted, not verified; it stands for the load.
#[verifier::external_body]
fn load16(bytes: &[u8], at: usize) -> (lane: Option<u32>)
    requires
        at + 16 <= bytes.len(),
    ensures
        lane matches Some(l) ==> l < 16,
{
    None
}

/// `line_end_neon(bytes, from)`, lines 71-116. `line_end` enters it with
/// `from <= bytes.len()`, and no slice is longer than `isize::MAX`.
#[verifier::loop_isolation(false)]
fn line_end_neon(bytes: &[u8], from: usize) -> usize
    requires
        from <= bytes.len(),
        bytes.len() <= isize::MAX,
{
    let end = bytes.len();
    let mut i = from;
    while i + 32 <= end
        invariant
            i <= end,
        decreases end - i,
    {
        if let Some(lane) = load16(bytes, i) {
            return i + lane as usize;
        }
        if let Some(lane) = load16(bytes, i + 16) {
            return i + 16 + lane as usize;
        }
        i += 32;
    }
    while i + 16 <= end
        invariant
            i <= end,
        decreases end - i,
    {
        if let Some(lane) = load16(bytes, i) {
            return i + lane as usize;
        }
        i += 16;
    }
    if i < end && end >= 16 {
        let base = end - 16;
        let keep: u64 = u64::MAX << ((i - base) * 4) as u64;
        if let Some(lane) = load16(bytes, base) {
            if keep != 0 {
                return base + lane as usize;
            }
        }
        return end;
    }
    while i < end && !is_line_ending_byte(bytes[i])
        invariant
            i <= end,
        decreases end - i,
    {
        i += 1;
    }
    i
}

fn is_line_ending_byte(byte: u8) -> bool {
    byte == 10 || byte == 13
}

} // verus!
