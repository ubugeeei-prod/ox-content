/-!
# `pair_scan.rs`: `vector::scan` stays inside `bytes`

A line-by-line model of `vector::scan`, which has the same index arithmetic
on aarch64 (lines 67-107) and x86-64 (lines 117-155). Its `pairs(at)` closure
loads sixteen bytes at `at` and sixteen at `at + 1`, so it reads
`[at, at + 17)`; it becomes `pairs p h` with `h : p + 17 ≤ len`, which has to
be proved at the call, so this file type-checking is the proof. `usize`
arithmetic goes through `add` or is preceded by a `have` saying it cannot
wrap.

Which lanes hold the pair is a parameter (`pairs` may report any lane), so
the result holds for every input byte. `scan` has no precondition: it starts
at 0, and no slice is longer than `isize::MAX`.

Checked with `lean pair_scan.lean`.
-/

namespace PairScan

/-- `usize` addition, which must not wrap. -/
@[inline] def add (a b : Nat) (_ : a + b < 2 ^ 64) : Nat := a + b

/-- Unfolds the checked arithmetic, then decides the bound. -/
macro "bound" : tactic => `(tactic| (simp -failIfUnchanged only [add] at *; omega))

-- `len` is `bytes.len()`, at most `isize::MAX`. `pairs p h` is the first
-- lane of `pairs(p)`, the AND of the compares at `p` and `p + 1`.
variable (len : Nat) (hlen : len < 2 ^ 63)
  (pairs : (p : Nat) → p + 17 ≤ len → Option (Fin 16))
include hlen

/-- Lines 98-104 (146-152): `while i + 17 <= len`, one step of sixteen pair
starts. Returns the match, or where the byte loop goes on. -/
def loop16 (i : Nat) (hi : i ≤ len) : Option Nat × Nat :=
  have _ : i + 17 < 2 ^ 64 := by bound
  if h : i + 17 ≤ len then
    match pairs i h with
    | some lane => (some (add i lane (by have := lane.isLt; bound)), i)
    | none => loop16 (i + 16) (by bound)
  else (none, i)
termination_by len - i

/-- The first of four lane results, at `i + 16 * k`. -/
def firstOf (i : Nat) (hi : i + 65 ≤ len) :
    Option (Fin 16) → Option (Fin 16) → Option (Fin 16) → Option (Fin 16) →
    Option Nat
  | some l, _, _, _ => some (add i l (by have := l.isLt; bound))
  | none, some l, _, _ => some (add (i + 16) l (by have := l.isLt; bound))
  | none, none, some l, _ => some (add (i + 32) l (by have := l.isLt; bound))
  | none, none, none, some l => some (add (i + 48) l (by have := l.isLt; bound))
  | none, none, none, none => none

/-- Lines 86-97 (133-145): `while i + 65 <= len`, four steps per iteration:
`pairs(i)`, `pairs(i + 16)`, `pairs(i + 32)`, `pairs(i + 48)`, the last of
which reads up to `i + 65`. -/
def loop64 (i : Nat) (hi : i ≤ len) : Option Nat × Nat :=
  have _ : i + 65 < 2 ^ 64 := by bound
  if h : i + 65 ≤ len then
    let m0 := pairs i (by bound)
    let m1 := pairs (i + 16) (by bound)
    let m2 := pairs (i + 32) (by bound)
    let m3 := pairs (i + 48) (by bound)
    match firstOf len hlen i h m0 m1 m2 m3 with
    | some found => (some found, i)
    | none => loop64 (i + 64) (by bound)
  else loop16 len hlen pairs i hi
termination_by len - i

/-- `vector::scan(bytes, first, second)`. -/
def scan : Option Nat × Nat := loop64 len hlen pairs 0 (by omega)

end PairScan
