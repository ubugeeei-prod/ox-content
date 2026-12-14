//! Kani harnesses for the `unsafe` loads in `line_scan.rs` and `x86.rs`.
//!
//! These run the real `line_end`, intrinsics included, on every input up to
//! [`MAX`] bytes and every start offset. Kani fails a harness on any
//! out-of-bounds read, so a pass shows the vector loads stay inside `bytes`
//! for those lengths. Lengths past [`MAX`] are covered by the unbounded
//! models next to this module (`line_scan.lean`, `.agda`, `.verus.rs`).

use super::line_end;

/// Two 32-byte steps, the 16-byte step and the overlapping tail all run
/// below this length.
const MAX: usize = 80;

#[kani::proof]
#[kani::unwind(81)]
fn line_end_reads_inside_bytes() {
    let storage: [u8; MAX] = kani::any();
    let len: usize = kani::any_where(|&len| len <= MAX);
    let from: usize = kani::any_where(|&from| from <= len);
    let end = line_end(&storage[..len], from);
    assert!(from <= end && end <= len);
}
