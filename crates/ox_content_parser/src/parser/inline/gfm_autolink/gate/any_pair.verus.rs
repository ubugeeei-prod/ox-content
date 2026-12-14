//! `gate/any_pair.rs`: `any_pair` stays inside `bytes`, checked by Verus.
//!
//! The aarch64 (lines 80-103) and x86-64 (136-159) `any_pair` bodies share
//! their index arithmetic; only the "any lane set" test differs (`vmaxvq_u8`
//! against `movemask`), which [`pair_lanes`] leaves open. Each
//! `pair_lanes(p.add(at))` is [`pair_lanes`], whose `requires` is that
//! function's `# Safety` contract (17 readable bytes), and the final
//! `*p.add(len - 1)` is [`read_byte`]. Verus also rejects any `usize`
//! operation that could wrap.
//!
//! Trusted: the bodies of [`pair_lanes`] (two loads one byte apart and the
//! compares) and [`read_byte`] (a raw one-byte read).
//!
//! Precondition: `len > 16`, the function's `# Safety` contract, which
//! `has_email_or_www` checks before the call (see `gate.verus.rs`).
//!
//! Checked with `verus --crate-type=lib --crate-name any_pair_verus
//! any_pair.verus.rs`.

use vstd::prelude::*;

verus! {

/// `pair_lanes(bytes.as_ptr().add(at))`, nonzero when a pair starts in
/// `[at, at + 16)`. Trusted; it stands for loads of `[at, at + 17)`.
#[verifier::external_body]
fn pair_lanes(bytes: &[u8], at: usize) -> (hit: bool)
    requires
        at + 17 <= bytes.len(),
{
    false
}

/// `*bytes.as_ptr().add(at)`. Trusted.
#[verifier::external_body]
fn read_byte(bytes: &[u8], at: usize) -> u8
    requires
        at < bytes.len(),
{
    0
}

/// `any_pair(bytes)`.
#[verifier::loop_isolation(false)]
fn any_pair(bytes: &[u8]) -> bool
    requires
        bytes.len() > 16,
        bytes.len() <= isize::MAX,
{
    let len = bytes.len();
    let mut i: usize = 0;
    while i + 64 < len
        invariant
            i <= len,
        decreases len - i,
    {
        let acc = pair_lanes(bytes, i) || pair_lanes(bytes, i + 16) || pair_lanes(bytes, i + 32)
            || pair_lanes(bytes, i + 48);
        if acc {
            return true;
        }
        i += 64;
    }
    let mut acc = pair_lanes(bytes, len - 17);
    while i + 16 < len
        invariant
            i <= len,
        decreases len - i,
    {
        acc = acc || pair_lanes(bytes, i);
        i += 16;
    }
    acc || read_byte(bytes, len - 1) == 64
}

} // verus!
