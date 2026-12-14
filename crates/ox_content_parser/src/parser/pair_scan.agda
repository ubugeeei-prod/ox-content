{-# OPTIONS --safe --without-K #-}

-- `pair_scan.rs`: the vector pair search stays inside `bytes`.
--
-- A line-by-line model of `vector::scan` (aarch64 lines 67-107, x86-64
-- lines 117-155; the two bodies do the same index arithmetic). The `pairs`
-- closure loads sixteen bytes at `at` and sixteen more at `at + 1`, so one
-- call reads `[at, at + 17)`: it becomes `pairs at h` with
-- `h : at + 17 ≤ len`. Which lanes match is a parameter, so the proof holds
-- for every input byte. NEON and SSE2 are in their targets' baselines.
--
-- No precondition: the scan starts at 0, and `bytes.len()` is at most
-- `isize::MAX` like any slice.
module parser.pair_scan where

open import Unsafe.Prelude

module _ (len : ℕ) (len<I : len < ISIZE)
         -- `narrow(pairs(at))`: the lowest lane `k` where `first` sits at
         -- `at + k` and `second` at `at + k + 1`.
         (pairs : (at : ℕ) → at + 17 ≤ len → Maybe (Fin 16)) where

  wraps-not : ∀ {i} c → T (c ≤ᵇ ISIZE) → i ≤ len → i + c < USIZE
  wraps-not c p = fits-usize c p len<I

  -- `i + 16 * k + lane`, the match a step reports.
  found : ∀ {p} → p ≤ len → Fin 16 → Maybe ℕ
  found {p} p≤len l = just (add p (toℕ l) (lane-fits _ len<I p≤len l))

  -- Lines 98-104 (x86 146-152): `while i + 17 <= len`, one step of sixteen
  -- pair starts.
  loop16 : (i : ℕ) → i ≤ len → Acc _<_ (len ∸ i) → Maybe ℕ × ℕ
  loop16 i i≤len (acc next) with add i 17 (wraps-not 17 _ i≤len) ≤? len
  ... | no _ = nothing , i
  ... | yes fits with pairs i fits
  ...   | just l = found i≤len l , i
  ...   | nothing =
    loop16 (i + 16) (prefix i 16 17 _ fits) (next (advance i 16 17 _ _ fits))

  -- Lines 86-97 (x86 133-145): `while i + 65 <= len`, four steps of
  -- sixteen at `i`, `i + 16`, `i + 32` and `i + 48`.
  loop64 : (i : ℕ) → i ≤ len → Acc _<_ (len ∸ i) → Maybe ℕ × ℕ
  loop64 i i≤len (acc next) with add i 65 (wraps-not 65 _ i≤len) ≤? len
  ... | no _ = loop16 i i≤len (<-wellFounded (len ∸ i))
  ... | yes fits
    with pairs i (prefix i 17 65 _ fits)
       | pairs (add i 16 (wraps-not 16 _ i≤len)) (step-in i 16 17 65 _ fits)
       | pairs (add i 32 (wraps-not 32 _ i≤len)) (step-in i 32 17 65 _ fits)
       | pairs (add i 48 (wraps-not 48 _ i≤len)) (step-in i 48 17 65 _ fits)
  ...   | just l | _ | _ | _ = found i≤len l , i
  ...   | nothing | just l | _ | _ =
    found (start-in {i + 16} {17} (step-in i 16 17 65 _ fits)) l , i
  ...   | nothing | nothing | just l | _ =
    found (start-in {i + 32} {17} (step-in i 32 17 65 _ fits)) l , i
  ...   | nothing | nothing | nothing | just l =
    found (start-in {i + 48} {17} (step-in i 48 17 65 _ fits)) l , i
  ...   | nothing | nothing | nothing | nothing =
    loop64 (i + 64) (prefix i 64 65 _ fits) (next (advance i 64 65 _ _ fits))

  -- `vector::scan(bytes, first, second)`: the first match, or where the
  -- byte loop has to continue.
  scan : Maybe ℕ × ℕ
  scan = loop64 0 z≤n (<-wellFounded len)
