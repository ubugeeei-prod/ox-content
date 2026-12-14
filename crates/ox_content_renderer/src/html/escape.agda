{-# OPTIONS --safe --without-K #-}

-- `escape.rs`: `push_run` (lines 196-230) writes only reserved, and commits
-- only written, bytes.
--
-- A line-by-line model of the copy. Each `copy_nonoverlapping(src.add(o),
-- dst.add(o), w)` (or single-byte `*dst.add(o) = *src.add(o)`) becomes
-- `copy o w …`, which needs `o + w ≤ len` (the read stays in `src`),
-- `at + o + w ≤ cap` (the write stays in the reserved capacity) and
-- `o ≤ k` for the `k` bytes already written (no uninitialised gap), so that
-- `set_len(at + len)` on line 228 only commits initialised bytes. `len - w`
-- goes through `sub`. The allocator is a parameter: the proof holds for any
-- capacity `reserve` returns, and a `reserve` panic is not undefined
-- behaviour.
--
-- Not modelled: that the two pointers do not overlap (`out` is borrowed
-- uniquely, so no `&str` can point into its buffer) and UTF-8 (a whole
-- `&str` is appended at the end of a `String`, a char boundary).
module html.escape where

open import Unsafe.Prelude
open import Unsafe.Output

module _ (grow : Grow) where

  -- One copy of `w` bytes at offset `o`, with `[0, k)` already written.
  copy : (b : Buf) {len : ℕ} (o w k : ℕ) → o + w ≤ len → at b + len ≤ cap b
       → o ≤ k → at b + k ≤ done b → Buf
  copy b o w k src room o≤k cov =
    write b (at b + o) w (≤-trans (+-monoʳ-≤ (at b) o≤k) cov) (later src room)

  -- After it, `[0, o + w)` is written.
  copied : ∀ b {len} o w k src room o≤k cov
         → at b + (o + w) ≤ done (copy b {len} o w k src room o≤k cov)
  copied b o w k src room o≤k cov =
    subst (_≤ done b ⊔ (at b + o + w)) (+-assoc (at b) o w)
          (m≤n⊔m (done b) (at b + o + w))

  nothing-yet : ∀ b → at b + 0 ≤ at b
  nothing-yet b = ≤-reflexive (+-identityʳ (at b))

  -- Two copies of `w` bytes, at `0` and at `len - w`, for `w ≤ len ≤ 2w`:
  -- lines 218-219 (`w = 8`) and 221-222 (`w = 4`).
  pair : (b : Buf) (len w : ℕ) → w ≤ len → len ∸ w ≤ w → at b + len ≤ cap b
       → at b ≤ done b → Buf
  pair b len w w≤len back room _ =
    let cov₀   = nothing-yet′ b
        first  = copy b 0 w 0 w≤len room z≤n cov₀
        cov₁   = copied b 0 w 0 w≤len room z≤n cov₀
        o      = sub len w w≤len
        second = copy first o w w (last-step w w≤len) room back cov₁
        all    = subst (λ n → at b + n ≤ done second) (m∸n+n≡m w≤len)
                       (copied first o w w (last-step w w≤len) room back cov₁)
    in move second len all
    where
      nothing-yet′ : ∀ b → at b + 0 ≤ done b
      nothing-yet′ b = ≤-trans (nothing-yet b) (at≤done b)

  -- Lines 224-226: bytes `0`, `len / 2` and `len - 1` for `1 ≤ len ≤ 3`.
  tiny-facts : ∀ len → 1 ≤ len → len < 4
             → (len / 2 + 1 ≤ len) × (len / 2 ≤ 1) × (len ∸ 1 ≤ len / 2 + 1)
  tiny-facts 1 _ _ = s≤s z≤n , z≤n , z≤n
  tiny-facts 2 _ _ = s≤s (s≤s z≤n) , s≤s z≤n , s≤s z≤n
  tiny-facts 3 _ _ = s≤s (s≤s z≤n) , s≤s z≤n , s≤s (s≤s z≤n)
  tiny-facts (suc (suc (suc (suc _)))) _ (s≤s (s≤s (s≤s (s≤s ()))))

  bytes : (b : Buf) (len : ℕ) → 1 ≤ len → len < 4 → at b + len ≤ cap b
        → at b ≤ done b → Buf
  bytes b len 1≤len len<4 room _
    with tiny-facts len 1≤len len<4
  ... | mid-in , mid≤1 , last≤ =
    let cov₀   = ≤-trans (nothing-yet b) (at≤done b)
        first  = copy b 0 1 0 1≤len room z≤n cov₀
        cov₁   = copied b 0 1 0 1≤len room z≤n cov₀
        middle = copy first (len / 2) 1 1 mid-in room mid≤1 cov₁
        cov₂   = copied first (len / 2) 1 1 mid-in room mid≤1 cov₁
        o      = sub len 1 1≤len
        last   = copy middle o 1 (len / 2 + 1) (last-step 1 1≤len) room last≤ cov₂
        all    = subst (λ n → at b + n ≤ done last) (m∸n+n≡m 1≤len)
                       (copied middle o 1 (len / 2 + 1) (last-step 1 1≤len)
                               room last≤ cov₂)
    in move last len all

  -- `push_run(out, src)` on `out` holding `b`, for `src.len() = len`.
  -- `nothing` is a path that leaves the `unsafe` block: `push_str` for
  -- `len > 16`, or a `reserve` panic.
  push-run : (b : Buf) (len : ℕ) → Maybe Buf
  push-run b len with len ≤? 16 | grow b len
  ... | no _       | _       = nothing
  ... | yes _      | nothing = nothing
  ... | yes len≤16 | just g  = just (body (regrow b len g) (Grown.fits g))
    where
      body : (b′ : Buf) → at b′ + len ≤ cap b′ → Buf
      body b′ room with 8 ≤? len | 4 ≤? len | 1 ≤? len
      ... | yes 8≤ | _ | _ = pair b′ len 8 8≤ (∸-monoˡ-≤ 8 len≤16) room (at≤done b′)
      ... | no ¬8 | yes 4≤ | _ =
        pair b′ len 4 4≤ (∸-monoˡ-≤ 4 (<⇒≤ (≰⇒> ¬8))) room (at≤done b′)
      ... | no ¬8 | no ¬4 | yes 1≤ = bytes b′ len 1≤ (≰⇒> ¬4) room (at≤done b′)
      ... | no _ | no _ | no ¬1 =
        -- `len == 0`: `set_len(at + 0)`.
        move b′ len (subst (λ n → at b′ + n ≤ done b′)
                              (sym (n<1⇒n≡0 (≰⇒> ¬1)))
                              (≤-trans (nothing-yet b′) (at≤done b′)))
