/-!
# `line_scan/x86.rs`: the SSE2 newline scan stays inside `bytes`

A line-by-line model of `line_end` (lines 10-22), `line_end_rest` (25-35) and
`line_end_sse2` (38-71). Each `newline_lanes(bytes, p)` (the `unsafe fn` at
line 78, whose contract is `p + 16 <= bytes.len()`) becomes `load p h`, and
`h : p + 16 ≤ len` has to be proved at the call, so this file type-checking
is the proof. `usize` arithmetic goes through `add`/`sub` or is preceded by a
`have` saying it cannot wrap; `u32` shifts go through `shl32`, which asks for
an amount below 32.

What the compare finds is a parameter (`load` may report any lane), so the
result holds for every input byte. `line_end` is entered with
`from <= bytes.len()` by every caller in the parser.

Checked with `lean x86.lean`.
-/

namespace LineScanX86

/-- `usize` addition, which must not wrap. -/
@[inline] def add (a b : Nat) (_ : a + b < 2 ^ 64) : Nat := a + b
/-- `usize` subtraction, which must not underflow. -/
@[inline] def sub (a b : Nat) (_ : b ≤ a) : Nat := a - b
/-- The amount of a `u32` shift, which must be below 32. -/
@[inline] def shl32 (k : Nat) (_ : k < 32) : Nat := k

/-- Unfolds the checked arithmetic, then decides the bound. -/
macro "bound" : tactic => `(tactic| (simp -failIfUnchanged only [add, sub, shl32] at *; omega))

-- `len` is `bytes.len()`, at most `isize::MAX`. `load p h` is
-- `newline_lanes(bytes, p)`: the lowest lane holding `\n` or `\r`.
variable (len : Nat) (hlen : len < 2 ^ 63)
  (load : (p : Nat) → p + 16 ≤ len → Option (Fin 16))
include hlen

/-- Lines 61-68: the overlapping tail re-reads `[end - 16, end)` and drops
the lanes below `at` with `u32::MAX << (at - base)`. -/
def tail (i : Nat) (hi : len < i + 16) (h16 : 16 ≤ len) : Nat :=
  if h : i < len then
    have _drop := shl32 (sub i (sub len 16 h16) (by bound)) (by bound)
    match load (sub len 16 h16) (by bound) with
    | some lane => add (sub len 16 h16) lane (by have := lane.isLt; bound)
    | none => len
  else i

/-- Lines 54-60: one `if at + 16 <= end` step, then the tail. -/
def step16 (i : Nat) (hi : i ≤ len) (hn : len < i + 32) (h16 : 16 ≤ len) : Nat :=
  have _ : i + 16 < 2 ^ 64 := by bound
  if h : i + 16 ≤ len then
    match load i h with
    | some lane => add i lane (by have := lane.isLt; bound)
    | none => tail len hlen load (i + 16) (by bound) h16
  else tail len hlen load i (by bound) h16

/-- Lines 47-53: `while at + 32 <= end`, one 32-lane mask from two loads,
`newline_lanes(at) | (newline_lanes(at + 16) << 16)`. -/
def loop32 (i : Nat) (hi : i ≤ len) (h16 : 16 ≤ len) : Nat :=
  have _ : i + 32 < 2 ^ 64 := by bound
  if h : i + 32 ≤ len then
    have _high := shl32 16 (by decide)
    match load i (by bound), load (i + 16) (by bound) with
    | some lane, _ => add i lane (by have := lane.isLt; bound)
    | none, some lane => add (i + 16) lane (by have := lane.isLt; bound)
    | none, none => loop32 (i + 32) h h16
  else step16 len hlen load i hi (by bound) h16
termination_by len - i

/-- `line_end_sse2(bytes, from)`, lines 38-71: requires `from <= end` and a
document at least one vector wide, as its `debug_assert!` says. -/
def lineEndSse2 (from_ : Nat) (h : from_ ≤ len) (h16 : 16 ≤ len) : Nat :=
  loop32 len hlen load from_ h h16

/-- `line_end_rest(bytes, from)`, lines 25-35: the vector scan only for a
document at least 16 bytes long; the byte loop indexes with bounds checks. -/
def lineEndRest (from_ : Nat) (h : from_ ≤ len) : Nat :=
  if h16 : 16 ≤ len then lineEndSse2 len hlen load from_ h h16 else from_

/-- `line_end(bytes, from)`, lines 10-22: one inline probe at `from`, then
the rest from `from + 16` or `from`. Either start is at most `len`. -/
def lineEnd (from_ : Nat) (h : from_ ≤ len) : Nat :=
  have _ : from_ + 16 < 2 ^ 64 := by bound
  if hp : from_ + 16 ≤ len then
    match load from_ hp with
    | some lane => add from_ lane (by have := lane.isLt; bound)
    | none => lineEndRest len hlen load (from_ + 16) hp
  else lineEndRest len hlen load from_ h

end LineScanX86
