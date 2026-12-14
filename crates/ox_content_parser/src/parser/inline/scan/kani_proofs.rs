//! Kani harnesses for the `unsafe` loads in `scan.rs`.
//!
//! Each runs one vector path of `next_inline_special`, intrinsics included,
//! on every input up to [`MAX`] bytes and every start offset. The x86-64
//! harnesses call the `#[target_feature]` functions directly: Kani cannot
//! execute `is_x86_feature_detected!`, and the dispatch is covered by the
//! models next to `scan.rs`.

/// Two 32-byte steps, the 16-byte step and the overlapping tail all run
/// below this.
const MAX: usize = 80;

fn input() -> ([u8; MAX], usize, usize) {
    let storage: [u8; MAX] = kani::any();
    let len: usize = kani::any_where(|&len| len <= MAX);
    let from: usize = kani::any_where(|&from| from <= len);
    (storage, len, from)
}

#[cfg(target_arch = "aarch64")]
#[kani::proof]
#[kani::unwind(81)]
fn neon_reads_inside_bytes() {
    let (storage, len, from) = input();
    let at = super::next_special_neon(&storage[..len], from);
    assert!(from <= at && at <= len);
}

#[cfg(target_arch = "x86_64")]
#[kani::proof]
#[kani::unwind(81)]
fn ssse3_reads_inside_bytes() {
    let (storage, len, from) = input();
    // SAFETY: the harness models a CPU with SSSE3.
    #[allow(unsafe_code)]
    let at = unsafe { super::next_special_ssse3(&storage[..len], from) };
    assert!(from <= at && at <= len);
}

#[cfg(target_arch = "x86_64")]
#[kani::proof]
#[kani::unwind(81)]
fn avx2_reads_inside_bytes() {
    let (storage, len, from) = input();
    // SAFETY: the harness models a CPU with AVX2.
    #[allow(unsafe_code)]
    let at = unsafe { super::next_special_avx2(&storage[..len], from) };
    assert!(from <= at && at <= len);
}
