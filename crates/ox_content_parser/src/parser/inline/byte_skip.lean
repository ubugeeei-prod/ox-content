/-!
# `byte_skip.rs`: `vector::next` stays inside `bytes[..limit]`

A line-by-line model of `next_in` (lines 60-69) and `vector::next`, which
has the same index arithmetic on aarch64 (lines 101-124) and x86-64
(155-179). Each `vld1q_u8(p.add(i))` / `_mm_loadu_si128(p.add(i))` becomes
`load p h` with `h : p + 16 ≤ bytes.len()`, which has to be proved at the
call from the loop guards and `limit <= bytes.len()`, so
this file type-checking is the proof. The tail mask `u64::MAX << ((i - base)
* 4)` (aarch64, four bits per lane) goes through `shl`, and
`u32::MAX << (i - base)` (x86-64, one bit per lane) through `shl32`.

What the compare finds is a parameter (`load` may report any lane), so the
result holds for every input byte.

Precondition: `from <= limit <= bytes.len()`. `next_in` checks only
`limit >= 16`; the rest is a `debug_assert!`, so release builds rely on the
callers: `bracket_match.rs` passes `cursor < limit = min(give_up, len)` or
`limit = len`, and `link_target.rs` passes `j < len` with `limit = len`. A
caller passing `limit > bytes.len()` would make the tail load read past the
slice, so `hlimit` below is a real obligation on them.

Checked with `lean byte_skip.lean`.
-/

namespace ByteSkip

/-- `usize` addition, which must not wrap. -/
@[inline] def add (a b : Nat) (_ : a + b < 2 ^ 64) : Nat := a + b
/-- `usize` subtraction, which must not underflow. -/
@[inline] def sub (a b : Nat) (_ : b ≤ a) : Nat := a - b
/-- The amount of a `u64` shift, which must be below 64. -/
@[inline] def shl (k : Nat) (_ : k < 64) : Nat := k
/-- The amount of a `u32` shift, which must be below 32. -/
@[inline] def shl32 (k : Nat) (_ : k < 32) : Nat := k

/-- Unfolds the checked arithmetic, then decides the bound. -/
macro "bound" : tactic =>
  `(tactic| (simp -failIfUnchanged only [add, sub, shl, shl32] at *; omega))

-- `len` is `bytes.len()`, at most `isize::MAX`, and `limit <= len`.
-- `load p h` is `mask(load(bytes.as_ptr().add(p)))`: the lowest flagged lane.
variable (len limit : Nat) (hlen : len < 2 ^ 63) (hlimit : limit ≤ len)
  (load : (p : Nat) → p + 16 ≤ len → Option (Fin 16))
include hlen hlimit

/-- Lines 115-121 (169-176): the overlapping tail re-reads
`[limit - 16, limit)` and drops the lanes below `i`. -/
def tail (i : Nat) (hi : limit < i + 16) (h16 : 16 ≤ limit) : Nat :=
  if h : i < limit then
    have _neon := shl (sub i (sub limit 16 h16) (by bound) * 4) (by bound)
    have _sse2 := shl32 (sub i (sub limit 16 h16) (by bound)) (by bound)
    match load (sub limit 16 h16) (by bound) with
    | some lane => add (sub limit 16 h16) lane (by have := lane.isLt; bound)
    | none => limit
  else limit

/-- Lines 108-114 (162-168): `while i + 16 <= limit`. -/
def loop (i : Nat) (hi : i ≤ limit) (h16 : 16 ≤ limit) : Nat :=
  have _ : i + 16 < 2 ^ 64 := by bound
  if h : i + 16 ≤ limit then
    match load i (by bound) with
    | some lane => add i lane (by have := lane.isLt; bound)
    | none => loop (i + 16) h h16
  else tail len limit hlen hlimit load i (by bound) h16
termination_by limit - i

/-- `next_in(bytes, from, limit)`: the vector path only for `limit >= 16`
and at least eight bytes to scan; the scalar path slices with bounds checks. -/
def nextIn (from_ : Nat) (hfrom : from_ ≤ limit) : Nat :=
  if h : limit ≥ 16 ∧ sub limit from_ hfrom ≥ 8 then
    loop len limit hlen hlimit load from_ hfrom h.1
  else limit

end ByteSkip
