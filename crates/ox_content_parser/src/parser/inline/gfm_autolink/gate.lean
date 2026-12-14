/-!
# `gfm_autolink/gate.rs`: `scan_vector` stays inside `bytes`

A line-by-line model of the generic `scan_vector::<P>` (lines 185-230) and of
the callers that establish its contract: `has_email_or_www` (86-102),
`exact_vector` (109-116) and the x86-64 `vector::scan` (269-278).

`P::pairs(p.add(at))` reads `[at, at + STEP + 1)`: it becomes
`pairs p h` with `h : p + s + 1 ≤ len`, which has to be proved at the call,
so this file type-checking is the proof. The model is generic in the step
`s` and the lane width `b` (`LANE_BITS`); the three implementations are
instances at the end: `Neon` (16, 4), `Sse2` (16, 1) and `Avx2` (32, 1).
The tail mask `u64::MAX << ((i - base) as u32 * LANE_BITS)` goes through
`shl`, which asks for an amount below 64.

Which lanes hold a needle, and what `check_lanes` concludes from them, is a
parameter (`pairs` may answer anything), so the result holds for every
input. `check_lanes` and the final `bytes[len - 1]` index with bounds checks.

Precondition of `scan_vector`: `bytes.len() > STEP`, and the CPU supports
`P`. `Avx2` runs only after `is_x86_feature_detected!("avx2")`, modelled as
`detect`, the only source of a `Has .avx2` proof.

Checked with `lean gate.lean`.
-/

namespace Gate

/-- `usize` addition, which must not wrap. -/
@[inline] def add (a b : Nat) (_ : a + b < 2 ^ 64) : Nat := a + b
/-- `usize` subtraction, which must not underflow. -/
@[inline] def sub (a b : Nat) (_ : b ≤ a) : Nat := a - b
/-- The amount of a `u64` shift, which must be below 64. -/
@[inline] def shl (k : Nat) (_ : k < 64) : Nat := k

/-- Unfolds the checked arithmetic, then decides the bound. -/
macro "bound" : tactic => `(tactic| (simp -failIfUnchanged only [add, sub, shl] at *; omega))

/-- The CPU features a `Pairs` implementation may need. -/
inductive Feature | avx2

/-- The running CPU supports `f`. Opaque: nothing in this file can prove it. -/
opaque Has : Feature → Prop

/-- `is_x86_feature_detected!(f)`: evidence when the CPU has `f`. -/
opaque detect (f : Feature) : Option (PLift (Has f))

section Generic

-- `len` is `bytes.len()`, at most `isize::MAX`, and longer than one step `s`
-- (between 1 and 32). `hshift` says a lane index below `s` times `b` bits stays below 64.
variable (len s b : Nat) (hlen : len < 2 ^ 63) (hs : 0 < s ∧ s ≤ 32) (hlong : s < len)
  (hshift : ∀ k, k < s → k * b < 64)
  /- `check_lanes::<P>(bytes, p, P::pairs(p.add(p)) & mask, bare)`. -/
  (pairs : (p : Nat) → p + s + 1 ≤ len → Bool)
include hlen hs hlong hshift

/-- Lines 221-229: the last step `[len - s - 1, len)` overlaps ground
already covered; `fresh` drops its lanes below `i`. -/
def tail (i : Nat) (hi : len ≤ i + s) : Bool :=
  have _ : 1 ≤ len := by bound
  if h : i < sub len 1 (by bound) then
    have _fresh := shl (sub i (sub (sub len s (by bound)) 1 (by bound)) (by bound) * b)
      (hshift _ (by bound))
    pairs (sub (sub len s (by bound)) 1 (by bound)) (by bound)
  else false

/-- Lines 212-217: `if i + step < len`, one step. -/
def step1 (i : Nat) (hi0 : i ≤ len) (hi : len ≤ i + 2 * s) : Bool :=
  have _ : i + s < 2 ^ 64 := by bound
  if h : i + s < len then
    pairs i (by bound) || tail len s b hlen hs hlong hshift pairs (i + s) (by bound)
  else tail len s b hlen hs hlong hshift pairs i (by bound)

/-- Lines 202-211: `if i + 2 * step < len`, two steps. -/
def step2 (i : Nat) (hi0 : i ≤ len) (hi : len ≤ i + 4 * s) : Bool :=
  have _ : i + 2 * s < 2 ^ 64 := by bound
  if h : i + 2 * s < len then
    pairs i (by bound) || pairs (i + s) (by bound)
      || step1 len s b hlen hs hlong hshift pairs (i + 2 * s) (by bound) (by bound)
  else step1 len s b hlen hs hlong hshift pairs i hi0 (by bound)

/-- Lines 193-201: `while i + 4 * step < len`, steps at `i + k * step`. -/
def loop4 (i : Nat) (hi : i ≤ len) : Bool :=
  have _ : i + 4 * s < 2 ^ 64 := by bound
  if h : i + 4 * s < len then
    pairs i (by bound) || pairs (i + 1 * s) (by bound)
      || pairs (i + 2 * s) (by bound) || pairs (i + 3 * s) (by bound)
      || loop4 (i + 4 * s) (by bound)
  else step2 len s b hlen hs hlong hshift pairs i hi (by bound)
termination_by len - i
decreasing_by bound

/-- `scan_vector::<P>(bytes, bare)`. -/
def scanVector : Bool := loop4 len s b hlen hs hlong hshift pairs 0 (by bound)

end Generic

section Callers

variable (len : Nat) (hlen : len < 2 ^ 63)
include hlen

/-- `exact_vector` on aarch64: `scan_vector::<Neon>`, step 16, four bits a
lane, for the `len > 16` its caller checked. -/
def exactNeon (pairs : (p : Nat) → p + 16 + 1 ≤ len → Bool) (h : 16 < len) : Bool :=
  scanVector len 16 4 hlen (by decide) h (by omega) pairs

/-- `has_email_or_www` on aarch64, lines 86-102: the vector paths only for
more than 16 bytes. `anyPair` is `any_pair::any_pair`, whose own contract is
`len > 16` (see `gate/any_pair.lean`). The short path is safe code. -/
def hasEmailOrWwwNeon (anyPair : 16 < len → Bool)
    (pairs : (p : Nat) → p + 16 + 1 ≤ len → Bool) (short : Bool) : Bool :=
  if h : len > 16 then
    if anyPair h then exactNeon len hlen pairs h else false
  else short

/-- x86-64 `vector::scan`, lines 269-278: `Avx2` (step 32) only for more than
32 bytes on a CPU that has it, otherwise `Sse2` (step 16, baseline), for the
`len > 16` `has_email_or_www` checked. -/
def scanX86 (h : 16 < len)
    (avx2 : Has .avx2 → (p : Nat) → p + 32 + 1 ≤ len → Bool)
    (sse2 : (p : Nat) → p + 16 + 1 ≤ len → Bool) : Bool :=
  if hl : len > 32 then
    match detect .avx2 with
    | some ⟨has⟩ => scanVector len 32 1 hlen (by decide) hl (by omega) (avx2 has)
    | none => scanVector len 16 1 hlen (by decide) h (by omega) sse2
  else scanVector len 16 1 hlen (by decide) h (by omega) sse2

end Callers

end Gate
