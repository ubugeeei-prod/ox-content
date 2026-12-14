{-# OPTIONS --safe --without-K #-}

-- `inline/byte_skip.rs`: the bracket / destination skips stay inside `bytes`.
--
-- A line-by-line model of `next_in` (lines 60-69) and `vector::next`
-- (aarch64 lines 101-124, x86-64 lines 155-179; the bodies do the same
-- index arithmetic). Each `vld1q_u8(p.add(at))` / `_mm_loadu_si128` becomes
-- `load at h` with `h : at + 16 ≤ len`. The tail drops the lanes below `i`
-- with `u64::MAX << ((i - base) * 4)` on aarch64 and `u32::MAX << (i - base)`
-- on x86-64; the model discharges both shifts. Which bytes are flagged is a
-- parameter, so the proof holds for every input byte.
--
-- Preconditions: `from <= limit <= bytes.len()`. The function only
-- `debug_assert!`s them, so in a release build they are the callers'
-- obligation: `bracket_match.rs` passes `limit = min(give_up, len)` or
-- `len` with `cursor < limit`, and `link_target.rs` passes `limit = len`
-- (via `next_destination_byte`) with `j < len`. `limit >= 16` is checked
-- by `next_in` itself.
module parser.inline.byte_skip where

open import Unsafe.Prelude

module _ (len : ℕ) (len<I : len < ISIZE)
         -- `mask::<BRACKETS>(vld1q_u8(p.add(at)))`: the lowest flagged lane.
         (load : (at : ℕ) → at + 16 ≤ len → Maybe (Fin 16))
         (limit : ℕ) (limit≤len : limit ≤ len) where

  limit<I : limit < ISIZE
  limit<I = ≤-<-trans limit≤len len<I

  -- `i + lane`, for a load at `i` below `limit`.
  lane-at : ∀ {i} → i ≤ limit → Fin 16 → ℕ
  lane-at {i} i≤ l = add i (toℕ l) (lane-fits _ limit<I i≤ l)

  -- A load that ends by `limit` ends inside `bytes`.
  in-bytes : ∀ {at} → at + 16 ≤ limit → at + 16 ≤ len
  in-bytes h = ≤-trans h limit≤len

  -- Lines 115-121 (x86 169-176): the overlapping tail re-reads
  -- `[limit - 16, limit)`.
  tail : (i : ℕ) → 16 ≤ limit → limit < i + 16 → ℕ
  tail i 16≤limit past with i <? limit
  ... | no _ = limit
  ... | yes i<limit
    with load (sub limit 16 16≤limit) (in-bytes (last-step 16 16≤limit))
  ...   | just l = lane-at (m∸n≤m limit 16) l
    where
      base≤i  = past-last 16 past
      lanes   = lanes-past-last 16 16≤limit i<limit base≤i
      _neon   = shl (sub i (limit ∸ 16) base≤i * 4) (*-monoˡ-< 4 lanes)
      _x86    = shl32 (sub i (limit ∸ 16) base≤i) (<-≤-trans lanes (lit _))
  ...   | nothing = limit

  -- Lines 108-114 (x86 162-168): `while i + 16 <= limit`.
  loop : (i : ℕ) → i ≤ limit → 16 ≤ limit → Acc _<_ (limit ∸ i) → ℕ
  loop i i≤ 16≤limit (acc next)
    with add i 16 (fits-usize 16 _ limit<I i≤) ≤? limit
  ... | no ¬fits = tail i 16≤limit (≰⇒> ¬fits)
  ... | yes fits with load i (in-bytes fits)
  ...   | just l = lane-at i≤ l
  ...   | nothing = loop (i + 16) fits 16≤limit (next (closer (s≤s z≤n) fits))

  -- `vector::next(bytes, from, limit)`, entered only with `limit >= 16`.
  vector-next : (from : ℕ) → from ≤ limit → 16 ≤ limit → ℕ
  vector-next from h 16≤limit = loop from h 16≤limit (<-wellFounded (limit ∸ from))

  -- Lines 60-69: `next_in`. `limit - from` is a `usize` subtraction, so it
  -- needs `from <= limit`; the scalar table walk below it is checked code.
  next-in : (from : ℕ) → from ≤ limit → ℕ
  next-in from h with 16 ≤? limit
  ... | no _ = from
  ... | yes 16≤limit with 8 ≤? sub limit from h
  ...   | yes _ = vector-next from h 16≤limit
  ...   | no _ = from
