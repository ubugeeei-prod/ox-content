{-# OPTIONS --safe --without-K #-}

-- Vocabulary shared by the Agda models that sit next to the Rust sources.
--
-- A model mirrors one function with `unsafe` in it. Every raw load or store
-- takes a proof that it is in bounds, every `usize` subtraction a proof that
-- it does not underflow, every `usize` addition a proof that it does not
-- wrap, and every `u64` shift a proof that its amount is below 64. The
-- model type-checking under `--safe` is the safety proof.
module Unsafe.Prelude where

open import Data.Nat public
open import Data.Nat.Properties public
open import Data.Fin public using (Fin; toℕ)
open import Data.Fin.Properties public using (toℕ<n)
open import Data.Maybe public using (Maybe; just; nothing)
open import Data.Bool public using (T)
open import Relation.Nullary public using (yes; no; ¬_)
open import Relation.Binary.PropositionalEquality public
  using (_≡_; refl; sym; subst; cong)
open import Induction.WellFounded public using (Acc; acc)
open import Data.Nat.Induction public using (<-wellFounded)

-- `usize::MAX + 1`, and the longest a Rust slice can be, `isize::MAX`.
USIZE : ℕ
USIZE = 2 ^ 64

ISIZE : ℕ
ISIZE = 2 ^ 63

-- `usize` addition, which must not wrap.
add : (a b : ℕ) → a + b < USIZE → ℕ
add a b _ = a + b

-- `usize` subtraction, which must not underflow.
sub : (a b : ℕ) → b ≤ a → ℕ
sub a b _ = a ∸ b

-- The amount of a `u64` shift, which must be below 64.
shl : (k : ℕ) → k < 64 → ℕ
shl k _ = k

------------------------------------------------------------------------
-- Arithmetic the models keep needing. Agda has no linear-arithmetic
-- decision procedure, so each step is a named lemma.

-- An offset at most `n` past something no longer than a slice cannot wrap.
no-wrap : ∀ {x n} c → x ≤ n → n < ISIZE → c ≤ ISIZE → x + c < USIZE
no-wrap {x} {n} c x≤n n<I c≤I =
  ≤-<-trans (+-monoˡ-≤ c x≤n) (+-mono-<-≤ n<I c≤I)

-- A small constant is below `isize::MAX`.
small : ∀ c → T (c ≤ᵇ ISIZE) → c ≤ ISIZE
small c p = ≤ᵇ⇒≤ c ISIZE p

-- Dropping part of a step that fits keeps it in bounds.
shorter : ∀ {i k n len} → k ≤ n → i + n ≤ len → i + k ≤ len
shorter {i} k≤n h = ≤-trans (+-monoʳ-≤ i k≤n) h

-- A step that fits starts inside.
start-in : ∀ {i n len} → i + n ≤ len → i ≤ len
start-in {i} {n} h = ≤-trans (m≤m+n i n) h

-- The second half of a step that fits, as `(i + a) + b`.
later : ∀ {i a b n len} → a + b ≤ n → i + n ≤ len → (i + a) + b ≤ len
later {i} {a} {b} {n} {len} ab≤n h =
  subst (_≤ len) (sym (+-assoc i a b)) (shorter ab≤n h)

-- Stepping forward shrinks the distance left to `len`.
closer : ∀ {i k len} → 0 < k → i + k ≤ len → len ∸ (i + k) < len ∸ i
closer {i} {k} 0<k h = ∸-monoʳ-< (m<m+n i 0<k) h

-- The last `w` bytes of `len`, as an in-bounds step.
last-step : ∀ {len} w → w ≤ len → (len ∸ w) + w ≤ len
last-step {len} w w≤len = ≤-reflexive (m∸n+n≡m w≤len)

-- A step that no longer fits starts past the last full one.
past-last : ∀ {i len} w → len < i + w → len ∸ w ≤ i
past-last {i} {len} w h =
  subst (len ∸ w ≤_) (m+n∸n≡m i w) (∸-monoˡ-≤ w (<⇒≤ h))

-- ... and fewer than `w` lanes past it while `i` is still inside.
lanes-past-last : ∀ {i len} w → w ≤ len → i < len → len ∸ w ≤ i
                → i ∸ (len ∸ w) < w
lanes-past-last {i} {len} w w≤len i<len base≤i =
  subst (i ∸ (len ∸ w) <_) (m∸[m∸n]≡n w≤len) (∸-monoˡ-< i<len base≤i)

------------------------------------------------------------------------
-- Additions for the parser models.

open import Data.Bool public using (Bool; true; false; _∨_; if_then_else_)
open import Data.Product public using (_×_; _,_)
open import Data.Unit public using (⊤; tt)
open import Relation.Nullary public using (Dec)

-- The amount of a `u32` shift, which must be below 32.
shl32 : (k : ℕ) → k < 32 → ℕ
shl32 k _ = k

-- The x86-64 extensions the parser detects at run time. A model of a
-- `#[target_feature]` function takes `Has f` for its feature, and the only
-- way to get one is the `yes` branch of the detection.
data Feature : Set where
  avx2 ssse3 : Feature

-- `i + c` for an `i` inside a slice: it cannot wrap.
fits-usize : ∀ {i len} c → T (c ≤ᵇ ISIZE) → len < ISIZE → i ≤ len → i + c < USIZE
fits-usize c p len<I i≤len = no-wrap c i≤len len<I (small c p)

-- `p + lane` for a lane of a `w`-lane load at `p`.
lane-fits : ∀ {p len w} → T (w ≤ᵇ ISIZE) → len < ISIZE → p ≤ len → (l : Fin w)
          → p + toℕ l < USIZE
lane-fits {p} {w = w} q len<I p≤len l =
  ≤-<-trans (+-monoʳ-≤ p (<⇒≤ (toℕ<n l))) (fits-usize w q len<I p≤len)

-- A constant inequality, decided by computation.
lit : ∀ {m n} → T (m ≤ᵇ n) → m ≤ n
lit {m} {n} p = ≤ᵇ⇒≤ m n p

-- A guard `i + n < len` read as a step of `n + 1` that fits.
strict : ∀ {i n len} → i + n < len → i + suc n ≤ len
strict {i} {n} {len} h = subst (_≤ len) (sym (+-suc i n)) h

-- Explicit forms of `shorter` and `later` with constant sizes. A guard
-- such as `i + 65 ≤ len` cannot be split back into `i` and `65` by
-- unification, so the models name both.
prefix : ∀ i {len} k n → T (k ≤ᵇ n) → i + n ≤ len → i + k ≤ len
prefix i k n p h = shorter {i} {k} {n} (lit p) h

-- A load of `w` bytes at `i + a`, inside a step of `n` bytes at `i`.
step-in : ∀ i {len} a w n → T (a + w ≤ᵇ n) → i + n ≤ len → (i + a) + w ≤ len
step-in i a w n p h = later {i} {a} {w} {n} (lit p) h

-- Moving `i` forward by `k` inside a step of `n`: closer to `len`.
advance : ∀ i {len} k n → T (1 ≤ᵇ k) → T (k ≤ᵇ n) → i + n ≤ len
        → len ∸ (i + k) < len ∸ i
advance i k n p q h = closer {i} {k} (lit p) (prefix i k n q h)

-- `len < i + w` and a forward step of `k`: still `len < (i + k) + w'` when
-- `w ≤ k + w'`.
still-past : ∀ {i k w w' len} → w ≤ k + w' → len < i + w → len < (i + k) + w'
still-past {i} {k} {w} {w'} {len} w≤ h =
  subst (len <_) (sym (+-assoc i k w')) (<-≤-trans h (+-monoʳ-≤ i w≤))

-- `len ≤ i + w`: everything from `len ∸ w` on has been reached.
reached : ∀ {i len} w → len ≤ i + w → len ∸ w ≤ i
reached {i} {len} w h = subst (len ∸ w ≤_) (m+n∸n≡m i w) (∸-monoˡ-≤ w h)

-- `m ∸ a ∸ b` and `m ∸ b ∸ a` are the same subtraction.
∸-swap : ∀ m a b → m ∸ a ∸ b ≡ m ∸ b ∸ a
∸-swap m a b rewrite ∸-+-assoc m a b | ∸-+-assoc m b a | +-comm a b = refl
