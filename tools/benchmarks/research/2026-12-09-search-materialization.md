# Defer search result facts until winners are known

[Abadi, Myers, DeWitt and Madden, Materialization Strategies in a Column-Oriented DBMS](https://www.cs.umd.edu/~abadi/papers/abadiicde2007.pdf)
examines when to turn compact intermediate state into wider output tuples.
This change independently adapts that idea to search ranking facts. It also
follows the hot-loop allocation discipline explored in
[Ragnar Groot Koerkamp's 1BRC work](https://curiouscoding.nl/posts/1brc/).

Previously every matching candidate owned a match-string vector, a field
vector and preformatted explanation strings, even when it would not be returned.
The candidate now stores a score and a deduplicated vector of borrowed
`(term, field, match-kind)` facts. Only selected documents allocate result matches,
field labels and human-readable explanations. The scoring expression and its
accumulation order are unchanged. Public results remain owned values; no
public API, lifetime requirement or index format changes.

First-seen match order is reconstructed from fact order. Tuple deduplication is
equivalent to the old fixed-prefix explanation-string deduplication. Fields and
reasons still use their original canonical sorting. Phrase facts share the same
representation. A public integration test for overlapping term/prefix/phrase
matches passes against both unchanged baseline and candidate, including exact
match order, field/reason strings and accessible labels. All 47 existing search
unit tests also pass.

## Uninstrumented latency pilot

Apple M2 Max, Rust 1.98.1, production bench profile, seven alternating rounds,
at least 100 ms per sample. The scaled indexes are generated from a shared
Markdown seed. Construction is outside timing; complete query timing includes
scoring, ranking, metadata, snippets, and result disposal.

| Documents  | Query / limit |      Base | Candidate | Speedup |
| ---------- | ------------- | --------: | --------: | ------: |
| rank-1000  | exact-k10     |  0.444 ms |  0.093 ms |   4.76x |
| rank-1000  | multi-k10     |  0.650 ms |  0.107 ms |   6.08x |
| rank-1000  | scoped-k10    |  0.327 ms |  0.237 ms |   1.38x |
| rank-1000  | narrow-k10    |  0.003 ms |  0.003 ms |   1.01x |
| rank-1000  | phrase-k10    |  1.080 ms |  0.307 ms |   3.52x |
| rank-50000 | exact-k10     | 26.407 ms |  4.665 ms |   5.66x |
| rank-50000 | multi-k10     | 36.981 ms |  5.215 ms |   7.09x |
| rank-50000 | scoped-k10    | 16.542 ms | 11.124 ms |   1.49x |
| rank-50000 | narrow-k10    |  0.003 ms |  0.003 ms |   1.00x |
| rank-50000 | phrase-k10    | 59.843 ms | 15.175 ms |   3.94x |

All 45 complete serialized result receipts match byte for byte. The pilot
baseline predates the separate top-k selection change, so these values must not
be multiplied by its speedup. Actions remeasures against the current base.
[All latency samples, compiler details and fingerprints](results/2026-12-09-materialization-arm-pilot.json)
identify the local working-tree candidate explicitly.

## Separate allocation-request profile

A different executable instruments `System` allocation calls for a 10,000-document
index. Index construction, warmup and JSON formatting are outside the counter
window. Both complete result sets match for every query. These are **allocation
requests and requested-byte traffic**, not RSS or retained memory. The counting
allocator is never used for latency measurements or production code.

| Query                    | Base requests | Candidate requests | Change | Base requested bytes | Candidate requested bytes |
| ------------------------ | ------------: | -----------------: | -----: | -------------------: | ------------------------: |
| configuration            |         70221 |              10271 | -85.4% |              9378518 |                   4024774 |
| configuration pipeline   |        110245 |              10325 | -90.6% |             10019265 |                   4026081 |
| "configuration pipeline" |        180253 |              40373 | -77.6% |             11709623 |                   4817639 |
| @guide configuration     |         67730 |              52790 | -22.1% |              4120397 |                   2784409 |
| configuratoin            |         70221 |              10271 | -85.4% |              9378518 |                   4024774 |

[Raw allocation counters and output fingerprints](results/2026-12-09-materialization-allocation-pilot.json)
are retained separately from latency results.

## Reproduction

`search_materialization` measures uninstrumented complete queries. The
`parser-perf` Actions matrix runs it in separate base/head targets for seven
alternating rounds with full-output checks. `search_allocations` profiles
allocation requests separately; the `allocation-perf` label selects its own
workflow, builds the same profiling driver against both revisions and verifies
complete result equality before reporting counts.

## x86 Actions result

[Latency run 48149895387](https://github.com/ubugeeei-prod/ox-content/actions/runs/48149895387)
measured head `c459c768` as merge `8a0895e5` against `9ad4a869`, with seven
alternating rounds, independent build targets and an uninstrumented executable.

| Documents | Query / limit |      Base | Candidate | Speedup |
| --------- | ------------- | --------: | --------: | ------: |
| 1,000     | exact-k10     |  0.503 ms |  0.124 ms |   4.05x |
| 1,000     | multi-k10     |  0.628 ms |  0.120 ms |   5.22x |
| 50,000    | exact-k10     | 46.598 ms |  8.759 ms |   5.32x |
| 50,000    | multi-k10     | 64.632 ms | 10.077 ms |   6.41x |
| 50,000    | phrase-k10    | 99.049 ms | 21.549 ms |   4.60x |
| 50,000    | scoped-k10    | 13.951 ms |  8.153 ms |   1.71x |

The narrow 50,000-document control was 1.86 to 1.85 microseconds. All 45
complete result receipts match byte for byte.
[Full latency samples](results/2026-12-09-materialization-x86.json) retain
revisions, environment, corpus and output fingerprints.

[Separate counter run 48149895811](https://github.com/ubugeeei-prod/ox-content/actions/runs/48149895811)
confirmed exact-query allocation requests of 70,221 to 10,271 (-85.4%) and
two-term requests of 110,245 to 10,325 (-90.6%). Counts for all five cases
exactly reproduced the local pilot, with byte-identical outputs.
[Raw x86 counters](results/2026-12-09-materialization-allocation-x86.json)
remain separate from latency.
