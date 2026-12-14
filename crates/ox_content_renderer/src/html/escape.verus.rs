//! `escape.rs`: `push_run` stays inside both buffers and initializes every
//! byte it counts, checked by Verus.
//!
//! `push_run` (lines 198-231). The `String`'s vector is [`Out`]: its length,
//! capacity and the ghost set of initialized offsets. `reserve`,
//! `copy_nonoverlapping`, the one-byte raw copies and `set_len` are trusted
//! stubs whose `requires` are their safety contracts: reads inside `src`,
//! writes inside the capacity, and `set_len` only over initialized bytes.
//! Verus also rejects any `usize` operation that could wrap.
//!
//! UTF-8 is not modelled: the bytes appended are all of `src`, a `&str`, in
//! order, at the end of `out`, which is the argument in the Rust comment.
//!
//! Checked with `verus --crate-type=lib --crate-name escape_verus
//! escape.verus.rs`.

use vstd::prelude::*;

verus! {

/// The vector behind `out`: `len`, `cap`, and which offsets hold
/// initialized bytes.
pub struct Out {
    pub len: usize,
    pub cap: usize,
    pub init: Ghost<spec_fn(int) -> bool>,
}

pub open spec fn valid(out: &Out) -> bool {
    &&& out.len <= out.cap
    &&& out.cap <= isize::MAX
    &&& forall|k: int| 0 <= k < out.len ==> #[trigger] (out.init@)(k)
}

/// `Vec::reserve(additional)`: returns only with that much spare capacity.
#[verifier::external_body]
fn reserve(out: &mut Out, additional: usize)
    requires
        valid(old(out)),
    ensures
        valid(final(out)),
        final(out).len == old(out).len,
        final(out).init@ == old(out).init@,
        final(out).cap >= final(out).len + additional,
{
}

/// `copy_nonoverlapping(src.add(from), dst.add(to), n)` with `dst` the
/// vector's pointer: `n` bytes of `src` to offset `to` of the buffer.
#[verifier::external_body]
fn copy(src: &[u8], from: usize, out: &mut Out, to: usize, n: usize)
    requires
        from + n <= src.len(),
        to + n <= old(out).cap,
    ensures
        final(out).len == old(out).len,
        final(out).cap == old(out).cap,
        forall|k: int| #[trigger] (final(out).init@)(k) == ((old(out).init@)(k) || (to <= k < to + n)),
{
}

/// `Vec::set_len(new_len)`: every byte below it must be initialized.
#[verifier::external_body]
fn set_len(out: &mut Out, new_len: usize)
    requires
        new_len <= old(out).cap,
        forall|k: int| 0 <= k < new_len ==> #[trigger] (old(out).init@)(k),
    ensures
        final(out).len == new_len,
        final(out).cap == old(out).cap,
        final(out).init@ == old(out).init@,
{
}

/// `push_run(out, src)`; the `len > 16` branch is the safe `push_str`.
fn push_run(out: &mut Out, src: &[u8])
    requires
        valid(old(out)),
        src.len() <= isize::MAX,
    ensures
        valid(final(out)),
{
    let len = src.len();
    if len > 16 {
        return;
    }
    reserve(out, len);
    let at = out.len;
    if len >= 8 {
        copy(src, 0, out, at, 8);
        copy(src, len - 8, out, at + len - 8, 8);
    } else if len >= 4 {
        copy(src, 0, out, at, 4);
        copy(src, len - 4, out, at + len - 4, 4);
    } else if len > 0 {
        copy(src, 0, out, at, 1);
        copy(src, len / 2, out, at + len / 2, 1);
        copy(src, len - 1, out, at + len - 1, 1);
    }
    assert forall|k: int| 0 <= k < at + len implies #[trigger] (out.init@)(k) by {
        if k >= at && len > 0 && len < 4 {
            assert(k == at || k == at + len / 2 || k == at + len - 1);
        }
    }
    set_len(out, at + len);
}

} // verus!
