{-# OPTIONS --safe --without-K #-}

-- `line_scan.rs`: `line_end_neon` stays inside `bytes`.
--
-- A line-by-line model of the aarch64 vector scan. Each
-- `vld1q_u8(bytes.as_ptr().add(p))` becomes `load p h`, where
-- `h : p + 16 ≤ len` has to be built where the load happens, so this module
-- type-checking under `--safe` is the proof. What the compare finds is a
-- parameter (`load` may report any lane), so it holds for every input byte.
module parser.line_scan where

open import Unsafe.Prelude

module _ (len : ℕ) (len<I : len < ISIZE)
         -- `classify(vld1q_u8(bytes.as_ptr().add(p)))`: the lowest flagged lane.
         (load : (p : ℕ) → p + 16 ≤ len → Maybe (Fin 16)) where

  -- `i + c` for an `i` still inside `bytes`.
  wraps-not : ∀ {i} c → T (c ≤ᵇ ISIZE) → i ≤ len → i + c < USIZE
  wraps-not c p i≤len = no-wrap c i≤len len<I (small c p)

  -- `p + lane` for a lane of a load at `p`.
  lane-in : ∀ {p} → p ≤ len → (l : Fin 16) → p + toℕ l < USIZE
  lane-in {p} p≤len l =
    ≤-<-trans (+-monoʳ-≤ p (<⇒≤ (toℕ<n l))) (wraps-not 16 _ p≤len)

  -- Lines 100-111: the overlapping tail re-reads `[len - 16, len)` and
  -- drops the lanes below `i` with `u64::MAX << ((i - base) * 4)`.
  tail : (i : ℕ) → len < i + 16 → ℕ
  tail i past with i <? len | 16 ≤? len
  ... | yes i<len | yes 16≤len
    with load (sub len 16 16≤len) (last-step 16 16≤len)
  ...   | just lane = add (len ∸ 16) (toℕ lane) (lane-in (m∸n≤m len 16) lane)
    where
      base≤i = past-last 16 past
      _drop  = shl (sub i (len ∸ 16) base≤i * 4)
                   (*-monoˡ-< 4 (lanes-past-last 16 16≤len i<len base≤i))
  ...   | nothing = len
  tail i past | _ | _ = i

  -- Lines 93-99: `while i + 16 <= end`.
  loop16 : (i : ℕ) → i ≤ len → Acc _<_ (len ∸ i) → ℕ
  loop16 i i≤len (acc next) with add i 16 (wraps-not 16 _ i≤len) ≤? len
  ... | no  ¬fits = tail i (≰⇒> ¬fits)
  ... | yes fits with load i fits
  ...   | just lane = add i (toℕ lane) (lane-in i≤len lane)
  ...   | nothing =
    loop16 (i + 16) fits (next (closer (s≤s z≤n) fits))

  -- Lines 82-92: `while i + 32 <= end`, two loads per step.
  loop32 : (i : ℕ) → i ≤ len → Acc _<_ (len ∸ i) → ℕ
  loop32 i i≤len (acc next) with add i 32 (wraps-not 32 _ i≤len) ≤? len
  ... | no  _    = loop16 i i≤len (<-wellFounded (len ∸ i))
  ... | yes fits with load i (shorter (≤ᵇ⇒≤ 16 32 _) fits)
  ...   | just lane = add i (toℕ lane) (lane-in i≤len lane)
  ...   | nothing with load (add i 16 (wraps-not 16 _ i≤len))
                            (later {a = 16} {b = 16} ≤-refl fits)
  ...     | just lane =
    add (i + 16) (toℕ lane) (lane-in (start-in (later {a = 16} ≤-refl fits)) lane)
  ...     | nothing =
    loop32 (i + 32) fits (next (closer (s≤s z≤n) fits))

  -- `line_end_neon(bytes, from)`: `line_end` enters it with `from <= len`.
  line-end-neon : (from : ℕ) → from ≤ len → ℕ
  line-end-neon from h = loop32 from h (<-wellFounded (len ∸ from))
