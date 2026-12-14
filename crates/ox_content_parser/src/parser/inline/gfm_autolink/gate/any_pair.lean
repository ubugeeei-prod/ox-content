/-!
# `gate/any_pair.rs`: `any_pair` stays inside `bytes`

A line-by-line model of `any_pair`, which has the same index arithmetic on
aarch64 (lines 80-103) and x86-64 (136-159). Each `pair_lanes(p.add(q))`
(the `unsafe fn` at line 62 / 117, which loads sixteen bytes at `q` and at
`q + 1`, so needs `q + 17` readable bytes) becomes `pairLanes q h` with
`h : q + 17 ≤ len`, and the raw `*p.add(len - 1)` becomes `byte q h` with
`h : q + 1 ≤ len`. Each has to be proved at the call, so this file
type-checking is the proof.

What the compares find is a parameter, so the result holds for every input
byte. Precondition: `bytes.len() > 16`, which `has_email_or_www` checks
before the call (see `../gate.lean`).

Checked with `lean any_pair.lean`.
-/

namespace AnyPair

/-- `usize` subtraction, which must not underflow. -/
@[inline] def sub (a b : Nat) (_ : b ≤ a) : Nat := a - b

/-- Unfolds the checked arithmetic, then decides the bound. -/
macro "bound" : tactic => `(tactic| (simp -failIfUnchanged only [sub] at *; omega))

-- `len` is `bytes.len()`, at most `isize::MAX` and more than 16.
-- `pairLanes q h`: whether any `@`, `ww` or `:/` starts in `[q, q + 16)`.
-- `byte q h`: whether `*p.add(q) == b'@'`.
variable (len : Nat) (hlen : len < 2 ^ 63) (hlong : 16 < len)
  (pairLanes : (q : Nat) → q + 17 ≤ len → Bool)
  (byte : (q : Nat) → q + 1 ≤ len → Bool)
include hlen hlong

/-- Lines 97-101 (153-157): `while i + 16 < len`, ORed into the accumulator,
then the last byte, which can only be an `@`. -/
def loop16 (acc : Bool) (i : Nat) (hi : i ≤ len) : Bool :=
  have _ : i + 16 < 2 ^ 64 := by bound
  if h : i + 16 < len then
    loop16 (acc || pairLanes i (by bound)) (i + 16) (by bound)
  else acc || byte (sub len 1 (by bound)) (by bound)
termination_by len - i

/-- Lines 86-96 (142-151): `while i + 64 < len`, four steps at once; then
the step ending exactly at `len`, `pair_lanes(p.add(len - 17))`. -/
def loop64 (i : Nat) (hi : i ≤ len) : Bool :=
  have _ : i + 64 < 2 ^ 64 := by bound
  if h : i + 64 < len then
    if pairLanes i (by bound) || pairLanes (i + 16) (by bound)
        || pairLanes (i + 32) (by bound) || pairLanes (i + 48) (by bound) then true
    else loop64 (i + 64) (by bound)
  else
    loop16 len hlen hlong pairLanes byte
      (pairLanes (sub len 17 (by bound)) (by bound)) i hi
termination_by len - i

/-- `any_pair(bytes)`. -/
def anyPair : Bool := loop64 len hlen hlong pairLanes byte 0 (by bound)

end AnyPair
