/-!
# `escape.rs`: `push_run` copies inside both buffers and initializes the run

A model of `push_run` (lines 198-230). For a run of `len ≤ 16` bytes it makes
two overlapping 8-byte copies, two overlapping 4-byte copies, or three
single-byte copies, each at the same offset in `src` and in the spare
capacity at `dst = out.as_ptr() + at`. `copies len` lists them as
`(offset, width)`; the subtractions in it go through `sub`, which asks for a
proof that they cannot underflow.

The obligations the `unsafe` block discharges in prose, proved here:

* `copies_in_run`: every copy lies in `[0, len)`, so it reads inside `src`
  and, with `out.reserve(len)` (line 204) giving `capacity ≥ at + len`,
  writes inside the buffer (`writes_in_capacity`).
* `copies_cover`: together the copies write all of `[0, len)`, so
  `set_len(at + len)` exposes only initialized bytes, and those bytes are
  `src` itself, a `&str` appended at a char boundary, so `out` stays UTF-8.

Not modelled: that `src` and `out`'s buffer do not overlap, which holds
because `out` is borrowed uniquely while `src` is a shared borrow.

Checked with `lean escape.lean`.
-/

namespace PushRun

/-- `usize` subtraction, which must not underflow. -/
@[inline] def sub (a b : Nat) (_ : b ≤ a) : Nat := a - b

/-- Lines 217-227: the copies for a run of `len` bytes, as
`(offset, width)` pairs. -/
def copies (len : Nat) : List (Nat × Nat) :=
  if h8 : len ≥ 8 then [(0, 8), (sub len 8 h8, 8)]
  else if h4 : len ≥ 4 then [(0, 4), (sub len 4 h4, 4)]
  else if h1 : len > 0 then [(0, 1), (len / 2, 1), (sub len 1 h1, 1)]
  else []

/-- Every copy stays inside the run, so it reads inside `src`. -/
theorem copies_in_run (len : Nat) (_ : len ≤ 16) :
    ∀ c ∈ copies len, c.1 + c.2 ≤ len := by
  unfold copies
  split
  · simp [sub]; omega
  · split
    · simp [sub]; omega
    · split
      · simp [sub]; omega
      · simp

/-- ... and writes inside the reserved spare capacity. -/
theorem writes_in_capacity (len at_ capacity : Nat) (h : len ≤ 16)
    (reserved : at_ + len ≤ capacity) :
    ∀ c ∈ copies len, at_ + c.1 + c.2 ≤ capacity := by
  intro c hc
  have := copies_in_run len h c hc
  omega

/-- The copies write every byte of the run, so `set_len(at + len)` covers
only bytes that were written. -/
theorem copies_cover (len : Nat) (_ : len ≤ 16) :
    ∀ k < len, ∃ c ∈ copies len, c.1 ≤ k ∧ k < c.1 + c.2 := by
  intro k hk
  unfold copies
  split
  · by_cases k < 8
    · exact ⟨(0, 8), by simp, by simp; omega⟩
    · exact ⟨(len - 8, 8), by simp [sub], by simp; omega⟩
  · split
    · by_cases k < 4
      · exact ⟨(0, 4), by simp, by simp; omega⟩
      · exact ⟨(len - 4, 4), by simp [sub], by simp; omega⟩
    · split
      · by_cases k = 0
        · exact ⟨(0, 1), by simp, by simp; omega⟩
        · by_cases k = len - 1
          · exact ⟨(len - 1, 1), by simp [sub], by simp; omega⟩
          · exact ⟨(len / 2, 1), by simp, by simp; omega⟩
      · omega

end PushRun
