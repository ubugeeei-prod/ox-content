{-# OPTIONS --safe --without-K #-}

-- Output buffers for the renderer models: a `Vec<u8>` (a `String`'s bytes)
-- written through its spare capacity and then committed with `set_len`.
--
-- `Buf` carries the three numbers the `unsafe` blocks juggle and the facts
-- that make them sound:
--
--   at   — the cursor; it is what `set_len` receives,
--   done — every byte below it is initialised,
--   cap  — `vec.capacity()`.
--
-- with `at ≤ done ≤ cap`. A write of `w` bytes at `p` needs `p + w ≤ cap`
-- (in bounds) and `p ≤ done` (it leaves no uninitialised gap), and moves
-- `done` up to cover it. Advancing `at` needs the bytes it passes to be
-- initialised, so `set_len(at)` is sound in every reachable state.
-- `reserve` may move the allocation, which keeps only the first `vec.len()`
-- bytes, so it is only offered right after `set_len(at)` and resets `done`
-- to `at`.
module Unsafe.Output where

open import Unsafe.Prelude
open import Data.Product public using (Σ; _×_; _,_; proj₁; proj₂)

record Buf : Set where
  field
    at   : ℕ
    done : ℕ
    cap  : ℕ
    at≤done  : at ≤ done
    done≤cap : done ≤ cap
    cap<I    : cap < ISIZE
open Buf public

-- A `String` as the caller hands it over: `len` initialised bytes.
fresh : (len cap : ℕ) → len ≤ cap → cap < ISIZE → Buf
fresh len cap len≤cap cap<I = record
  { at = len ; done = len ; cap = cap
  ; at≤done = ≤-refl ; done≤cap = len≤cap ; cap<I = cap<I }

-- `ptr::write`, `copy_nonoverlapping` or a vector write of `w` bytes at `p`.
write : (b : Buf) (p w : ℕ) → p ≤ done b → p + w ≤ cap b → Buf
write b p w _ fits = record b
  { done     = done b ⊔ (p + w)
  ; at≤done  = ≤-trans (at≤done b) (m≤m⊔n (done b) (p + w))
  ; done≤cap = ⊔-lub (done≤cap b) fits }

written : ∀ b p w p≤d fits → p + w ≤ done (write b p w p≤d fits)
written b p w _ _ = m≤n⊔m (done b) (p + w)

-- `at += n`, over bytes that have been written.
move : (b : Buf) (n : ℕ) → at b + n ≤ done b → Buf
move b n h = record b { at = at b + n ; at≤done = h }

-- What `vec.reserve(n)` hands back when it does not panic: a capacity of at
-- least `vec.len() + n`, and never more than `isize::MAX` (beyond that it
-- panics with "capacity overflow", which is not undefined behaviour).
record Grown (b : Buf) (n : ℕ) : Set where
  field
    cap′   : ℕ
    fits   : at b + n ≤ cap′
    cap′<I : cap′ < ISIZE

-- The allocator is a parameter: the models hold for every answer it gives,
-- `nothing` standing for the panic.
Grow : Set
Grow = (b : Buf) (n : ℕ) → Maybe (Grown b n)

-- `vec.set_len(at); vec.reserve(n)` (`at ≤ done` makes the `set_len` sound).
regrow : (b : Buf) (n : ℕ) → Grown b n → Buf
regrow b n g = record
  { at = at b ; done = at b ; cap = Grown.cap′ g
  ; at≤done = ≤-refl ; done≤cap = start-in (Grown.fits g)
  ; cap<I = Grown.cap′<I g }

------------------------------------------------------------------------
-- Arithmetic.

-- Anything below the capacity can be added to without wrapping.
under-cap : ∀ {x} (b : Buf) → x ≤ cap b → x < USIZE
under-cap b x≤cap = ≤-<-trans x≤cap (<-trans (cap<I b) (≤ᵇ⇒≤ _ _ _))

-- `min(n, w)` is at most both.
min-left : ∀ n w → n ⊓ w ≤ n
min-left = m⊓n≤m

min-right : ∀ n w → n ⊓ w ≤ w
min-right = m⊓n≤n
