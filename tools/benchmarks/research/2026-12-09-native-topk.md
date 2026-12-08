# Native top-k selection

[ABC234 D](https://atcoder.jp/contests/abc234/editorial/3231) motivates keeping only
useful winners. [Hoare's FIND](https://courses.cs.vt.edu/~cs3114/Summer17/Notes/Supplemental/p321-hoare.pdf)
and [Rust's selection primitive](https://doc.rust-lang.org/std/primitive.slice.html#method.select_nth_unstable_by)
avoid sorting discarded candidates. The candidate partitions when the requested
limit is below half the candidate count, then sorts the retained prefix with the
unchanged descending-score/ascending-document-index comparator. Near-full
results retain the full-sort path. The threshold filter excludes NaNs before
selection; zero limits and oversized limits are valid.

The result-limit differential test compares full serialized results against the
complete-ranking path across ties, scopes, phrases, fuzzy/prefix queries,
thresholds and eleven limits. A separate case exercises non-finite scores.

## Local screening

Apple M2 Max, Rust 1.98.1, optimized bench profile, seven alternating rounds,
at least 100 ms per sample. These are complete search calls over **generated**
32/1,000/50,000-document indexes with a shared real Markdown seed. Document
construction and indexing are outside timing. Measurements include result
construction and disposal. They do not represent a measured 50,000-page site.

The pilot measured the initial inline selection implementation. The final source
extracts the same selection procedure into `query/ranking.rs` to satisfy the
350-line source limit; Actions measures that clean revision again.

| Documents  | Query / limit |      Base | Candidate | Time change |
| ---------- | ------------- | --------: | --------: | ----------: |
| rank-1000  | exact-k10     |  0.436 ms |  0.404 ms |       -7.3% |
| rank-1000  | multi-k10     |  0.627 ms |  0.607 ms |       -3.1% |
| rank-1000  | scoped-k10    |  0.321 ms |  0.320 ms |       -0.4% |
| rank-1000  | narrow-k10    |  0.003 ms |  0.003 ms |       +0.1% |
| rank-50000 | exact-k10     | 26.002 ms | 23.866 ms |       -8.2% |
| rank-50000 | multi-k10     | 36.496 ms | 35.083 ms |       -3.9% |
| rank-50000 | scoped-k10    | 15.956 ms | 15.270 ms |       -4.3% |
| rank-50000 | narrow-k10    |  0.003 ms |  0.003 ms |       +0.5% |

Small/narrow cases ranged from -1.1% to +1.9%; the useful gains are the broad
queries, not the tiny control cases. All 36 workloads had identical complete
serialized results. [Every sample and output fingerprint](results/2026-12-09-ranking-arm-pilot.json)
is retained, including the uncommitted pilot source hash.

## Reproduction

The `search_ranking` bench writes TSV timings and, when `OX_CONTENT_PERF_OUTPUT`
is set, complete serialized result receipts. `OX_CONTENT_PERF_MILLIS` sets each
sample duration and `OX_CONTENT_PERF_FIXTURES` supplies a shared fixture root.
The `parser-perf` Actions workflow copies the same driver into the current base,
builds separate base/head targets, compares every receipt and alternates order
for seven rounds. It also runs the existing parser and fuzzy-search controls.

## x86 screening before delayed materialization

[Actions run 48145311268](https://github.com/ubugeeei-prod/ox-content/actions/runs/48145311268)
compared PR head `3d4e1ecc` on current main. All 36 outputs matched, but the
50,000-document default-limit exact query improved only 2.1%, and several
scoped/small cases regressed slightly. This revision is held for re-evaluation
after removing eager explanation allocations, which dominated the query cost.
[Full x86 screening samples](results/2026-12-09-ranking-x86-screening.json)
are preserved rather than selecting only favorable cases.
