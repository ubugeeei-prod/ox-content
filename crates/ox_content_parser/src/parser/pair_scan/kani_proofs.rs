//! Kani harness for the `unsafe` loads in `pair_scan.rs`.
//!
//! Runs the real `vector::scan`, intrinsics included, on every input up to
//! [`MAX`] bytes and every needle pair. Kani fails on any out-of-bounds read,
//! so a pass shows the paired loads stay inside `bytes` for those lengths;
//! longer inputs are covered by the unbounded models next to `pair_scan.rs`.

#![cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]

use super::vector::scan;

/// One 64-pair step, a 16-pair step and a byte remainder all run below this.
const MAX: usize = 90;

#[kani::proof]
#[kani::unwind(8)]
fn scan_reads_inside_bytes() {
    let storage: [u8; MAX] = kani::any();
    let len: usize = kani::any_where(|&len| len <= MAX);
    let (found, from) = scan(&storage[..len], kani::any(), kani::any());
    assert!(from <= len);
    if let Some(at) = found {
        assert!(at + 1 < len);
    }
}
