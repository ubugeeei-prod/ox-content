# Specialize single-term ranking facts

This change independently applies allocation avoidance from
[1BRC experiments](https://curiouscoding.nl/posts/1brc/) and inexpensive metadata
filtering before string comparisons, as illustrated by
[Abseil's compact metadata](https://abseil.io/about/design/swisstables).
No implementation is copied. Public APIs, persisted indexes, scoring expressions
and floating-point accumulation order remain unchanged. No dependency or unsafe
production code is added.

## Selected representation

Choose the fact-storage type once per query. A non-fuzzy query with one exact
term, or a prefix resolving to one vocabulary term, uses a private inline
`Option<&str>` and a `u16` containing the four-field by four-kind Boolean set.
It avoids allocating facts for every matching document. Multi-term, phrase,
fuzzy and multiple-prefix-term queries use the previous borrowed-tuple vector.
Both types instantiate the same scoring and result-construction procedure.

Prefix resolution peeks at two matching vocabulary terms, then replays those
two entries and directly traverses the remaining iterator. It preserves term
order without rescanning, allocating a term plan, or chaining an extra branch
through every remaining vocabulary entry. Legacy tuple deduplication compares
field/kind metadata before potentially comparing strings.

The single-term precondition is checked by dispatch, including phrase and
explicit-prefix exclusions. A debug assertion also checks the private invariant.
The vector fallback retains unbounded query size. Only returned documents
materialize owned matches, field labels and reason strings.

## Validation and local screening

56 unit tests and the public result-parity integration test pass. An independent
legacy-tuple oracle covers every field/kind bit, empty and Unicode terms,
duplicates and first-seen order; the inline store is checked against that oracle
for every single-term combination. Public limit/threshold tests cover the same
search entry point with prefix, fuzzy, phrase and refinement queries.

Apple M2 Max, Rust 1.98.1, seven alternating rounds, 100 ms per sample, independent
build targets and identical copied drivers. Baseline production is `5e8c97fd`,
which already contains the previous five optimizations. Index construction is
outside query timing. All 81 timed result receipts and 21 additional untimed
prefix/fuzzy/overlap/repeated-token receipts match byte for byte.

| Generated index  | Complete query / limit     |      Base | Candidate | Time change |
| ---------------- | -------------------------- | --------: | --------: | ----------: |
| 1,000 documents  | exact-k10                  |  75.02 us |  43.43 us |      -42.1% |
| 50,000 documents | exact-k10                  |  2.907 ms |  1.311 ms |      -54.9% |
| 50,000 documents | multi-k10                  |  3.501 ms |  3.522 ms |       +0.6% |
| 50,000 documents | scoped-k10                 |  1.655 ms |  1.227 ms |      -25.9% |
| 50,000 documents | phrase-k10                 | 13.411 ms | 13.318 ms |       -0.7% |
| 50,000 documents | single-match prefix-k10    |  3.142 ms |  1.511 ms |      -51.9% |
| 50,000 documents | two-match prefix-k10       |  3.774 ms |  3.738 ms |       -1.0% |
| 50,000 documents | vocabulary-wide prefix-k10 |  6.963 ms |  7.023 ms |       +0.9% |
| 50,000 documents | fuzzy-k10                  |  5.884 ms |  5.727 ms |       -2.7% |

The 1,000-document vocabulary-wide prefix control changed +2.6% (about 3 us);
other 1,000-document k10 fallback controls changed -1.5% to +0.8%. These are
loaded native queries, not NAPI decoding, browser navigation or site builds.
[All samples, source patch, compiler and fingerprints](results/2026-12-09-single-term-arm-pilot.json)
identify the working-tree pilot. Clean x86 measurements gate adoption. Separate
speedups are not multiplied.

## Separate allocation-request profile

The counting executable profiles 10,000 documents, excluding index construction,
warmup and output serialization. It verifies complete results separately from
latency. These are allocation requests and requested-byte traffic, not RSS or
retained memory. Timing never uses the instrumented allocator.

| Query mode               | Base requests | Candidate requests | Base requested bytes | Candidate requested bytes |
| ------------------------ | ------------: | -----------------: | -------------------: | ------------------------: |
| exact                    |        10,270 |                270 |            3,624,774 |                 2,664,054 |
| two terms                |        10,324 |             10,324 |            3,626,081 |                 3,626,081 |
| phrase                   |        40,372 |             40,372 |            4,417,639 |                 4,417,639 |
| scoped exact             |         2,789 |                289 |              915,519 |                   674,799 |
| fuzzy typo               |        10,270 |             10,270 |            3,624,774 |                 3,624,774 |
| single-match prefix      |        10,279 |                279 |            3,625,368 |                 2,664,648 |
| vocabulary-wide prefix   |        10,269 |             10,269 |            3,624,718 |                 3,624,718 |
| exact with fuzzy enabled |        10,270 |             10,270 |            3,624,774 |                 3,624,774 |

## Rejected representations retained as evidence

| Attempt                                         | Observed limitation                                                                                    | Preserved evidence                                                                                                                                                                                                               |
| ----------------------------------------------- | ------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Plain two-element inline vector                 | Local phrase +9.6%; exact requested traffic increased from 3.625 to 5.286 MB.                          | [Samples, source patch and counters](results/2026-12-09-inline-facts-arm-pilot.json)                                                                                                                                             |
| Grouped facts in a wider enum with Vec fallback | x86 two-term +14.7% in ranking and +4.5% in materialization despite large single-term gains.           | [Ranking](results/2026-12-09-packed-v1-ranking-x86-screening.json), [materialization](results/2026-12-09-packed-v1-materialization-x86-screening.json), [local pilot](results/2026-12-09-packed-facts-arm-pilot.json)            |
| Exact-sized boxed slices                        | Reallocation on each extra term caused local phrase +27.0%.                                            | [Source patch, samples and counters](results/2026-12-09-exact-box-facts-rejected.json)                                                                                                                                           |
| Geometrically grown boxed slots                 | Both x86 drivers still showed two-term +7.9%.                                                          | [Ranking](results/2026-12-09-geometric-facts-ranking-x86-screening.json), [materialization](results/2026-12-09-geometric-facts-materialization-x86-screening.json), [local pilot](results/2026-12-09-boxed-slots-arm-pilot.json) |
| First typed dispatcher                          | Local phrase +8.2% and vocabulary-wide prefix +9.4%; refined metadata comparisons and iterator replay. | [Source patch, all samples and counters](results/2026-12-09-typed-facts-v1-screening.json)                                                                                                                                       |

These versions are not selected for adoption. Keeping the tuple-vector path for
queries with multiple contributing terms avoids forcing every query into the
single-term layout.
