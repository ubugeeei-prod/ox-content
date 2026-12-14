# Safety proofs for `unsafe` code

The parser and renderer use `unsafe` for SIMD loads, raw-pointer copies and
`set_len` on output buffers. Each of those sites carries proofs that it is
memory safe, written with four tools so they can be compared side by side.
The proofs sit next to the Rust they cover:

| next to `foo.rs`  | tool  | what is checked                                     |
| ----------------- | ----- | --------------------------------------------------- |
| `foo.lean`        | Lean 4 | a line-by-line model, by type checking             |
| `foo.agda`        | Agda 2 | a line-by-line model, by type checking (`--safe`)  |
| `foo.verus.rs`    | Verus | the Rust body with intrinsics stubbed, by SMT      |
| `foo/kani_proofs.rs` | Kani  | the real code, by bounded model checking           |

`verification/run.sh [lean|agda|verus|kani]` runs them; CI runs all four in
`.github/workflows/verify-unsafe.yml`.

## What "safe" means here

For every `unsafe` block the proofs establish:

- every raw load and store is inside its buffer (`p + width ≤ len` for
  reads, `p + width ≤ capacity` for writes);
- every `usize` subtraction does not underflow and every addition does not
  wrap, given that no slice is longer than `isize::MAX`;
- every shift amount is below the operand width;
- `set_len(n)` only commits bytes that were written;
- `#[target_feature]` functions are only reached after the feature was
  detected;
- the preconditions of `unsafe fn`s hold at their call sites, and the
  preconditions of safe wrappers (`from <= len`, `limit <= len`) are written
  down with the callers that guarantee them.

What a SIMD compare *finds* is left open (a parameter in Lean and Agda, an
`external_body` result in Verus), so the result holds for every input byte.
Where safety does depend on it — the escapers rely on a zero byte never being
flagged, so the first flagged lane lies inside the live bytes — the fact is
proved separately (table lemmas, and a bit-vector lemma for the SWAR masks).

## Coverage

| Rust site                                     | Lean | Agda | Verus | Kani |
| --------------------------------------------- | :--: | :--: | :---: | :--: |
| `parser/line_scan.rs` `line_end_neon`         |  ✓   |  ✓   |   ✓   |  …   |
| `parser/line_scan/x86.rs` `line_end`          |  ✓   |  ✓   |   ✓   |  ✓¹  |
| `parser/pair_scan.rs` `vector::scan`          |  ✓   |  ✓   |   ✓   |  …   |
| `parser/inline/byte_skip.rs` `vector::next`   |  ✓   |  ✓   |   ✓   |  …   |
| `parser/inline/scan.rs` NEON / SSSE3 / AVX2   |  ✓   |      |   ✓   |  …   |
| `parser/inline/gfm_autolink/gate.rs`          |  ✓   |      |   ✓   |  …   |
| `parser/inline/gfm_autolink/gate/any_pair.rs` |  ✓   |      |   ✓   |  …   |
| `renderer/html/escape.rs` `push_run`          |  ✓   |  ✓   |   ✓   |      |
| `renderer/html/escape/short.rs`               |      |      |       |      |
| `renderer/html/escape/fused.rs`               |      |      |       |      |
| `renderer/html/heading.rs` `push_ascii_slug`  |      |      |       |      |
| `renderer/html/autolink/gate.rs`              |      |      |       |      |

… harness written, run pending. ¹ Kani checks the architecture it runs on:
aarch64 locally, x86-64 in CI.

Not covered, on purpose: the `GlobalAlloc` wrappers in
`ox_content_profiler` and the benches (pure delegation to `System`), the
N-API calls in `ox_content_napi` (an FFI contract none of these tools can
see), and `ox_content_allocator::Box` (its safety is a lifetime argument;
storing `&'a mut T` instead of `NonNull<T>` would remove the `unsafe`).

## Comparison

Measured on the sites all four cover so far (Apple M-series, cold runs):

|                           | Lean 4 | Agda 2              | Verus | Kani |
| ------------------------- | -----: | ------------------: | ----: | ---: |
| lines (all files so far)  |    731 | 389 + 239 shared    |   951 |  172 |
| check time, per file      |   0-3s | 3-6s                | 0-19s | see PR |

|                          | Lean 4               | Agda 2                  | Verus                     | Kani                     |
| ------------------------ | -------------------- | ----------------------- | ------------------------- | ------------------------ |
| checks                   | a model              | a model                 | the Rust body, stubbed intrinsics | the real code     |
| bound on input length    | none                 | none                    | none                      | yes (`MAX` per harness)  |
| arithmetic obligations   | `omega`, automatic   | hand-written lemmas     | automatic (Z3)            | automatic (CBMC)         |
| overflow / shift checks  | modelled explicitly  | modelled explicitly     | built in                  | built in                 |
| bit-vector lemmas        | `bv_decide`          | by hand                 | `by (bit_vector)`         | automatic, bounded       |
| SIMD semantics           | abstracted           | abstracted              | abstracted (trusted stubs) | executed if Kani supports the intrinsic |
| drift from the Rust code | possible             | possible                | possible, but the body is Rust | none                |
| trusted base             | Lean kernel (+ `ofReduceBool` for `bv_decide`) | Agda `--safe` | Verus, Z3, the stubs | Kani, CBMC, the bound |

In short: Kani is the cheapest to write and the only one that checks the
code that ships, but only up to a length and only for intrinsics it can
execute. Verus gives unbounded proofs with almost no proof text beyond loop
invariants, at the price of trusting a stub per intrinsic. Lean gives the
same unbounded guarantee as a small, readable model where `omega` and
`bv_decide` discharge almost everything. Agda gives the same guarantee with
the smallest trusted base, but every arithmetic step is a named lemma, which
makes it the most expensive to write and to keep in sync.
