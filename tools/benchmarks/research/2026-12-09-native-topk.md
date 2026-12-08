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

## Selection after reducing candidate width

The new experiment uses the late-materialization candidate as its baseline,
so it measures selection's incremental contribution rather than attributing
allocation savings to sorting. Selection targets `limit - 1`, with an explicit
zero-limit branch. [Rust's current source](https://doc.rust-lang.org/src/core/slice/sort/select.rs.html)
special-cases index zero as a minimum scan, which also covers a single winner.

[Daniel Lemire's heap/QuickSelect comparison](https://lemire.me/blog/2017/06/14/quickselect-versus-binary-heap-for-top-k-queries/)
shows why the best method depends on k and cache footprint.
[Cao et al., WSC 2025](https://www.informs-sim.org/wsc25papers/con229.pdf)
likewise finds different heap/selection crossovers across sample sizes and
quantiles. Their scalar-array timings are not claimed as search speedups here.
Rust's in-place introselect remains the candidate because the scoring map has
already collected all candidates; a bounded heap at this stage would not
remove that map or its memory use. All complete-query controls are remeasured.

### Incremental local measurement

Apple M2 Max, Rust 1.98.1, seven alternating rounds and the same complete-query
driver. Baseline `7bff2ab1` contains late materialization; candidate `5c39e16d`
adds selection. Both production revisions are committed.

| Documents | Query / limit |      Base | Candidate | Change |
| --------- | ------------- | --------: | --------: | -----: |
| 1,000     | exact-k10     |  91.12 us |  74.58 us | -18.1% |
| 1,000     | multi-k10     | 104.61 us |  87.77 us | -16.1% |
| 50,000    | exact-k1      |  4.570 ms |  2.649 ms | -42.0% |
| 50,000    | exact-k10     |  4.583 ms |  2.848 ms | -37.9% |
| 50,000    | multi-k10     |  5.147 ms |  3.410 ms | -33.7% |
| 50,000    | scoped-k10    | 11.140 ms | 10.762 ms |  -3.4% |

All 36 complete outputs are identical. Tiny narrow controls ranged from +0.1%
to +0.9%; the largest +0.9% is about 23 nanoseconds. Full-return limits retain
the old sorting path. [All samples and source fingerprints](results/2026-12-09-ranking-lean-arm-pilot.json)
are preserved. These values measure the incremental selection change directly;
no multiplication of independently measured speedups is used.

### Incremental x86 Actions confirmation

[Run 48154040518](https://github.com/ubugeeei-prod/ox-content/actions/runs/48154040518)
compared clean `cd3dd869` against the already materialized `7bff2ab1`,
seven alternating rounds on Ubuntu x86-64. All 36 complete outputs match.

| Documents | Query / limit |      Base | Candidate | Change |
| --------- | ------------- | --------: | --------: | -----: |
| 1,000     | exact-k10     | 147.98 us |  95.40 us | -35.5% |
| 1,000     | multi-k10     | 132.08 us | 128.46 us |  -2.7% |
| 50,000    | exact-k1      |  8.916 ms |  7.434 ms | -16.6% |
| 50,000    | exact-k10     |  8.538 ms |  7.127 ms | -16.5% |
| 50,000    | multi-k10     | 10.350 ms |  8.978 ms | -13.3% |
| 50,000    | scoped-k10    |  8.141 ms |  8.176 ms |  +0.4% |

Tiny narrow controls varied +0.2% to +1.5% (about 30 ns at most);
full-return small controls varied up to +2.3%. The useful result is the
13-17% broad 50,000-document improvement after allocation savings, not
the much larger local ARM percentage. [Raw incremental x86 samples](results/2026-12-09-ranking-lean-x86.json)
retain every case and exact revisions.

The independent final-head confirmations for
[tokenization](results/2026-12-09-tokenization-x86-confirmation.json) and
[late materialization](results/2026-12-09-materialization-x86-confirmation.json)
are also retained here. They confirm the earlier direction on another runner;
individual runs are not pooled across environments.

## Lint guard measurement integrity

An unrelated lint performance guard failed on the integrated search revision:
[run 48168909737](https://github.com/ubugeeei-prod/ox-content/actions/runs/48168909737)
reported English serial 21.027 to 32.260 ms (+53.4%), while Japanese serial
was 19.993 to 19.758 ms. The lint/parser/allocator/AST sources and Cargo manifests
and lockfile had no diff between those revisions; allocation counts and
requested bytes were also identical. This does not establish the cause of the
timing difference. The [failed samples](results/2026-12-09-lint-unpaired-failure.json)
are retained.

The guard now builds both independent executables before measuring either,
then alternates base/head process order across seven rounds on each corpus.
Each process retains the original seven warm runs. The reported timing is the
median of process medians. Every raw process result, executable/driver hash,
revision and execution order is uploaded. Corpus drift and nonpositive or
nonfinite timings fail. Allocation comparison conservatively uses the minimum
base and maximum head traffic across processes; these are requested bytes,
not RSS. The existing 25% serial regression and allocation gates are unchanged.
CLI binaries are likewise both built before timing starts.

Harness tests use fake executables to check alternation, aggregation, workload
drift and invalid timing rejection; a deliberately slow head must still fail
the existing report's regression assertion. Actions measures the real binaries.
