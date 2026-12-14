/-!
# `inline/scan.rs`: the three vector scans stay inside `bytes`

Line-by-line models of `next_special_neon` (lines 87-140),
`next_special_ssse3` (153-203), `next_special_avx2` (217-250) and the x86-64
dispatch in `next_inline_special` (260-279).

* Each 16-byte load of the input, `vld1q_u8(bytes.as_ptr().add(p))` or
  `_mm_loadu_si128(..)`, becomes `load16 p h` with `h : p + 16 ≤ len`; each
  32-byte `_mm256_loadu_si256` becomes `load32 p h` with `h : p + 32 ≤ len`.
* The nibble tables are `[u8; 16]`, read whole from offset 0: `table 0 h`
  with `h : 0 + 16 ≤ 16`.
* The tail masks `u64::MAX << ((i - base) * 4)` (NEON) and
  `u32::MAX << (i - base)` (SSSE3, AVX2) go through `shl` / `shl32`.
* `next_special_ssse3` and `next_special_avx2` are `#[target_feature]`
  `unsafe fn`s: calling one on a CPU without the feature is undefined. The
  models take a proof of `Has f`, and the only way to obtain one is the
  answer of `detect`, which stands for `is_x86_feature_detected!`.

What the classifier finds is a parameter (the loads may report any lane), so
the results hold for every input byte. The callers (`marker_scan.rs`) pass
`from <= bytes.len()`; the scans need it only so `i + 32` cannot wrap.

Checked with `lean scan.lean`.
-/

namespace InlineScan

/-- `usize` addition, which must not wrap. -/
@[inline] def add (a b : Nat) (_ : a + b < 2 ^ 64) : Nat := a + b
/-- `usize` subtraction, which must not underflow. -/
@[inline] def sub (a b : Nat) (_ : b ≤ a) : Nat := a - b
/-- The amount of a `u64` shift, which must be below 64. -/
@[inline] def shl (k : Nat) (_ : k < 64) : Nat := k
/-- The amount of a `u32` shift, which must be below 32. -/
@[inline] def shl32 (k : Nat) (_ : k < 32) : Nat := k
/-- A 16-byte load from a 16-entry nibble table. -/
@[inline] def table (p : Nat) (_ : p + 16 ≤ 16) : Unit := ()

/-- Unfolds the checked arithmetic, then decides the bound. -/
macro "bound" : tactic =>
  `(tactic| (simp -failIfUnchanged only [add, sub, shl, shl32] at *; omega))

/-- The CPU features the x86-64 paths enable. -/
inductive Feature | ssse3 | avx2

/-- The running CPU supports `f`. Opaque: nothing in this file can prove it. -/
opaque Has : Feature → Prop

/-- `is_x86_feature_detected!(f)`: evidence when the CPU has `f`. -/
opaque detect (f : Feature) : Option (PLift (Has f))

-- `len` is `bytes.len()`, at most `isize::MAX`. The loads return the lowest
-- flagged lane of the vector at `p`.
variable (len : Nat) (hlen : len < 2 ^ 63)
  (load16 : (p : Nat) → p + 16 ≤ len → Option (Fin 16))
  (load32 : (p : Nat) → p + 32 ≤ len → Option (Fin 32))
include hlen

/-! ## The 16-byte scans: NEON and SSSE3 share their index arithmetic -/

/-- NEON lines 122-134, SSSE3 192-200: the overlapping tail re-reads
`[end - 16, end)` and drops the lanes below `i`. -/
def tail16 (i : Nat) (hi : len < i + 16) : Nat :=
  if h : i < len ∧ len ≥ 16 then
    have _neon := shl (sub i (sub len 16 h.2) (by bound) * 4) (by bound)
    have _sse := shl32 (sub i (sub len 16 h.2) (by bound)) (by bound)
    match load16 (sub len 16 h.2) (by bound) with
    | some lane => add (sub len 16 h.2) lane (by have := lane.isLt; bound)
    | none => len
  else i

/-- NEON lines 115-121, SSSE3 185-191: `while i + 16 <= end`. -/
def loop16 (i : Nat) (hi : i ≤ len) : Nat :=
  have _ : i + 16 < 2 ^ 64 := by bound
  if h : i + 16 ≤ len then
    match load16 i h with
    | some lane => add i lane (by have := lane.isLt; bound)
    | none => loop16 (i + 16) h
  else tail16 len hlen load16 i (by bound)
termination_by len - i

/-- NEON lines 104-114, SSSE3 174-184: `while i + 32 <= end`, two loads. -/
def loop32 (i : Nat) (hi : i ≤ len) : Nat :=
  have _ : i + 32 < 2 ^ 64 := by bound
  if h : i + 32 ≤ len then
    match load16 i (by bound) with
    | some lane => add i lane (by have := lane.isLt; bound)
    | none =>
      match load16 (i + 16) (by bound) with
      | some lane => add (i + 16) lane (by have := lane.isLt; bound)
      | none => loop32 (i + 32) h
  else loop16 len hlen load16 i hi
termination_by len - i

/-- `next_special_neon(bytes, from)`: both tables, then the scan. -/
def nextSpecialNeon (from_ : Nat) (h : from_ ≤ len) : Nat :=
  have _low := table 0 (by decide)
  have _high := table 0 (by decide)
  loop32 len hlen load16 from_ h

/-- `next_special_ssse3(bytes, from)`: the same scan, on an SSSE3 CPU. -/
def nextSpecialSsse3 (_ : Has .ssse3) (from_ : Nat) (h : from_ ≤ len) : Nat :=
  have _low := table 0 (by decide)
  have _high := table 0 (by decide)
  loop32 len hlen load16 from_ h

/-! ## The AVX2 scan: 32 bytes per load -/

/-- Lines 239-247: the tail re-reads `[end - 32, end)` and drops the lanes
below `i` with `u32::MAX << (i - base)`. -/
def tail32 (i : Nat) (hi : len < i + 32) : Nat :=
  if h : i < len ∧ len ≥ 32 then
    have _drop := shl32 (sub i (sub len 32 h.2) (by bound)) (by bound)
    match load32 (sub len 32 h.2) (by bound) with
    | some lane => add (sub len 32 h.2) lane (by have := lane.isLt; bound)
    | none => len
  else i

/-- Lines 232-238: `while i + 32 <= end`. -/
def loopAvx2 (i : Nat) (hi : i ≤ len) : Nat :=
  have _ : i + 32 < 2 ^ 64 := by bound
  if h : i + 32 ≤ len then
    match load32 i h with
    | some lane => add i lane (by have := lane.isLt; bound)
    | none => loopAvx2 (i + 32) h
  else tail32 len hlen load32 i (by bound)
termination_by len - i

/-- `next_special_avx2(bytes, from)`, on an AVX2 CPU. The tables are loaded
as 16 bytes and broadcast to both lanes. -/
def nextSpecialAvx2 (_ : Has .avx2) (from_ : Nat) (h : from_ ≤ len) : Nat :=
  have _low := table 0 (by decide)
  have _high := table 0 (by decide)
  loopAvx2 len hlen load32 from_ h

/-- `next_inline_special` on x86-64, lines 260-279: each feature-gated scan
runs only with the evidence its detection branch produced. `scalar` is
`next_inline_special_scalar`, safe code. -/
def nextInlineSpecialX86 (scalar : Nat → Nat) (from_ : Nat) (h : from_ ≤ len) :
    Nat :=
  match detect .avx2 with
  | some ⟨avx2⟩ => nextSpecialAvx2 len hlen load32 avx2 from_ h
  | none =>
    match detect .ssse3 with
    | some ⟨ssse3⟩ => nextSpecialSsse3 len hlen load16 ssse3 from_ h
    | none => scalar from_

end InlineScan
