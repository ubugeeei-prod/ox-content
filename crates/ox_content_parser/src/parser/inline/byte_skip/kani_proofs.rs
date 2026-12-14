//! Kani harness for the `unsafe` loads in `byte_skip.rs`.
//!
//! Runs the real `next_bracket_byte` / `next_destination_byte`, intrinsics
//! included, on every input up to [`MAX`] bytes and every `from <= limit`.
//! The vector path's `from <= limit <= bytes.len()` precondition is only a
//! `debug_assert!`, so the harness assumes it the way the callers in
//! `bracket_match.rs` and `link_target.rs` guarantee it.

use super::{next_bracket_byte, next_destination_byte};

/// Two 16-byte steps and the overlapping tail all run below this.
const MAX: usize = 48;

#[kani::proof]
#[kani::unwind(49)]
fn next_bracket_byte_reads_inside_limit() {
    let storage: [u8; MAX] = kani::any();
    let len: usize = kani::any_where(|&len| len <= MAX);
    let limit: usize = kani::any_where(|&limit| limit <= len);
    let from: usize = kani::any_where(|&from| from <= limit);
    let at = next_bracket_byte(&storage[..len], from, limit);
    assert!(from <= at && at <= limit);
}

#[kani::proof]
#[kani::unwind(49)]
fn next_destination_byte_reads_inside_bytes() {
    let storage: [u8; MAX] = kani::any();
    let len: usize = kani::any_where(|&len| len <= MAX);
    let from: usize = kani::any_where(|&from| from <= len);
    let at = next_destination_byte(&storage[..len], from);
    assert!(from <= at && at <= len);
}
