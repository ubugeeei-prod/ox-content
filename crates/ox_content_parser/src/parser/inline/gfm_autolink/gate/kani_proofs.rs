//! Kani harnesses for the `unsafe` loads in `gate.rs` and `any_pair.rs`.
//!
//! These run the real gate, intrinsics included, on every input up to
//! [`MAX`] bytes. On aarch64 that is the NEON `any_pair` and
//! `scan_vector::<Neon>`; on x86-64 the SSE2 ones (Kani cannot execute
//! `is_x86_feature_detected!`, so the AVX2 step is left to the models).

#![cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]

/// Four 16-byte steps plus every remainder shape run below this.
const MAX: usize = 70;

#[kani::proof]
#[kani::unwind(71)]
fn has_email_or_www_reads_inside_bytes() {
    let storage: [u8; MAX] = kani::any();
    let len: usize = kani::any_where(|&len| len <= MAX);
    let mut bare = kani::any();
    let _ = super::has_email_or_www(&storage[..len], &mut bare);
}

#[kani::proof]
#[kani::unwind(71)]
fn any_pair_reads_inside_bytes() {
    let storage: [u8; MAX] = kani::any();
    let len: usize = kani::any_where(|&len| 16 < len && len <= MAX);
    // SAFETY: `any_pair` requires more than 16 bytes, assumed above.
    #[allow(unsafe_code)]
    let _ = unsafe { super::any_pair::any_pair(&storage[..len]) };
}

#[cfg(target_arch = "x86_64")]
#[kani::proof]
#[kani::unwind(71)]
fn sse2_scan_reads_inside_bytes() {
    let storage: [u8; MAX] = kani::any();
    let len: usize = kani::any_where(|&len| 16 < len && len <= MAX);
    let mut bare = kani::any();
    // SAFETY: SSE2 is baseline on x86-64 and the length is above one step.
    #[allow(unsafe_code)]
    let _ = unsafe { super::scan_vector::<super::vector::Sse2>(&storage[..len], &mut bare) };
}
