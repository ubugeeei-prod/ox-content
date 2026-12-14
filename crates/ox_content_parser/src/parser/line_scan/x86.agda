{-# OPTIONS --safe --without-K #-}

-- `line_scan/x86.rs`: the SSE2 newline scan stays inside `bytes`.
--
-- A line-by-line model of `line_end` (lines 10-22), `line_end_rest`
-- (25-35) and `line_end_sse2` (38-71). Each call of the `unsafe fn`
-- `newline_lanes(bytes, at)` (78-93), whose contract is
-- `at + 16 <= bytes.len()`, becomes `lanes at h`, and `h` has to be built
-- at the call. What the compare finds is a parameter (`lanes` may report any
-- lane), so the proof holds for every input byte. SSE2 is in the x86-64
-- baseline, so there is no feature to detect.
--
-- Precondition: `from <= bytes.len()`, which every caller of
-- `line_scan::line_end` meets by passing a position inside the document.
module parser.line_scan.x86 where

open import Unsafe.Prelude

module _ (len : ℕ) (len<I : len < ISIZE)
         -- `newline_lanes(bytes, at)`: the lowest lane holding `\n` or `\r`.
         (lanes : (at : ℕ) → at + 16 ≤ len → Maybe (Fin 16)) where

  wraps-not : ∀ {i} c → T (c ≤ᵇ ISIZE) → i ≤ len → i + c < USIZE
  wraps-not c p = fits-usize c p len<I

  lane-at : ∀ {p} → p ≤ len → Fin 16 → ℕ
  lane-at {p} p≤len l = add p (toℕ l) (lane-fits _ len<I p≤len l)

  -- Lines 61-68: the overlapping tail re-reads `[end - 16, end)` and drops
  -- the lanes below `at` with `u32::MAX << (at - base)`.
  tail : (at : ℕ) → 16 ≤ len → len < at + 16 → ℕ
  tail at 16≤len past with at <? len
  ... | no _ = at
  ... | yes at<len with lanes (sub len 16 16≤len) (last-step 16 16≤len)
  ...   | just l = lane-at (m∸n≤m len 16) l
    where
      base≤at = past-last 16 past
      _drop   = shl32 (sub at (len ∸ 16) base≤at)
                      (<-≤-trans (lanes-past-last 16 16≤len at<len base≤at) (lit _))
  ...   | nothing = len

  -- Lines 54-60: one more 16-byte step, run at most once.
  step16 : (at : ℕ) → at ≤ len → 16 ≤ len → len < at + 32 → ℕ
  step16 at at≤len 16≤len past with add at 16 (wraps-not 16 _ at≤len) ≤? len
  ... | no ¬fits = tail at 16≤len (≰⇒> ¬fits)
  ... | yes fits with lanes at fits
  ...   | just l = lane-at at≤len l
  ...   | nothing = tail (at + 16) 16≤len (still-past {k = 16} ≤-refl past)

  -- Lines 47-53: `while at + 32 <= end`, two vectors folded into one mask
  -- with `newline_lanes(bytes, at + 16) << 16`.
  loop32 : (at : ℕ) → at ≤ len → 16 ≤ len → Acc _<_ (len ∸ at) → ℕ
  loop32 at at≤len 16≤len (acc next)
    with add at 32 (wraps-not 32 _ at≤len) ≤? len
  ... | no ¬fits = step16 at at≤len 16≤len (≰⇒> ¬fits)
  ... | yes fits with lanes at (shorter {at} {16} (lit _) fits)
                    | lanes (add at 16 (wraps-not 16 _ at≤len))
                            (later {a = 16} {b = 16} ≤-refl fits)
  ...   | just l | _ = lane-at at≤len l
  ...   | nothing | just l = add (at + 16) (toℕ l) (lane-fits _ len<I high-in l)
    where
      high-in = start-in (later {a = 16} {b = 16} ≤-refl fits)
      _high   = shl32 16 (lit _)
  ...   | nothing | nothing =
    loop32 (at + 32) fits 16≤len (next (closer (s≤s z≤n) fits))

  -- Lines 38-71: `line_end_sse2`, which needs a document a vector wide.
  line-end-sse2 : (from : ℕ) → from ≤ len → 16 ≤ len → ℕ
  line-end-sse2 from h 16≤len = loop32 from h 16≤len (<-wellFounded (len ∸ from))

  -- Lines 25-35: only a document at least 16 bytes long reaches the vector
  -- scan; shorter ones are walked with checked indexing.
  line-end-rest : (from : ℕ) → from ≤ len → ℕ
  line-end-rest from h with 16 ≤? len
  ... | yes 16≤len = line-end-sse2 from h 16≤len
  ... | no _ = from

  -- Lines 10-22: one inline probe, then the rest out of line.
  line-end : (from : ℕ) → from ≤ len → ℕ
  line-end from h with add from 16 (wraps-not 16 _ h) ≤? len
  ... | no _ = line-end-rest from h
  ... | yes fits with lanes from fits
  ...   | just l = lane-at h l
  ...   | nothing = line-end-rest (from + 16) fits
