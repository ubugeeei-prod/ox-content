/-!
# `line_scan.rs`: `line_end_neon` stays inside `bytes`

A line-by-line model of the aarch64 vector scan. Each
`vld1q_u8(bytes.as_ptr().add(at))` becomes `load at h`, and `h : at + 16 ≤ len`
has to be proved where the load happens, so this file type-checking is the
proof. `usize` arithmetic either goes through `add`/`sub`, which ask for a
proof that it cannot wrap, or is preceded by a `have` saying so, and the
`u64::MAX << k` mask goes through `shl`, which asks for `k < 64`.

What the compare finds is a parameter (`load` may report any lane), so the
result holds for every input byte.

Checked with `lean line_scan.lean`.
-/

namespace LineScan

/-- `usize` addition, which must not wrap. -/
@[inline] def add (a b : Nat) (_ : a + b < 2 ^ 64) : Nat := a + b
/-- `usize` subtraction, which must not underflow. -/
@[inline] def sub (a b : Nat) (_ : b ≤ a) : Nat := a - b
/-- The amount of a `u64` shift, which must be below 64. -/
@[inline] def shl (k : Nat) (_ : k < 64) : Nat := k

/-- Unfolds the checked arithmetic, then decides the bound. -/
macro "bound" : tactic => `(tactic| (simp -failIfUnchanged only [add, sub, shl] at *; omega))

-- `len` is `bytes.len()`, at most `isize::MAX`. `load p h` is
-- `classify(vld1q_u8(bytes.as_ptr().add(p)))`: the lowest flagged lane.
variable (len : Nat) (hlen : len < 2 ^ 63)
  (load : (p : Nat) → p + 16 ≤ len → Option (Fin 16))
include hlen

/-- Lines 100-111: the overlapping tail re-reads `[len - 16, len)` and drops
the lanes below `i` with `u64::MAX << ((i - base) * 4)`. -/
def tail (i : Nat) (hi : len < i + 16) : Nat :=
  if h : i < len ∧ len ≥ 16 then
    have _drop := shl (sub i (sub len 16 h.2) (by bound) * 4) (by bound)
    match load (sub len 16 h.2) (by bound) with
    | some lane => add (sub len 16 h.2) lane (by have := lane.isLt; bound)
    | none => len
  else i

/-- Lines 93-99: `while i + 16 <= end`. -/
def loop16 (i : Nat) (hi : i ≤ len) : Nat :=
  have _ : i + 16 < 2 ^ 64 := by bound
  if h : i + 16 ≤ len then
    match load i h with
    | some lane => add i lane (by have := lane.isLt; bound)
    | none => loop16 (i + 16) h
  else tail len hlen load i (by bound)
termination_by len - i

/-- Lines 82-92: `while i + 32 <= end`, two loads per step. -/
def loop32 (i : Nat) (hi : i ≤ len) : Nat :=
  have _ : i + 32 < 2 ^ 64 := by bound
  if h : i + 32 ≤ len then
    match load i (by bound) with
    | some lane => add i lane (by have := lane.isLt; bound)
    | none =>
      match load (i + 16) (by bound) with
      | some lane => add (i + 16) lane (by have := lane.isLt; bound)
      | none => loop32 (i + 32) h
  else loop16 len hlen load i hi
termination_by len - i

/-- `line_end_neon(bytes, from)`: `line_end` enters it with `from <= len`. -/
def lineEndNeon (from_ : Nat) (h : from_ ≤ len) : Nat :=
  loop32 len hlen load from_ h

end LineScan
