# Search specialization experiments: rejected

**No production specialization from this investigation is shipped.** The final
change expands performance controls and preserves successful and unfavorable
experiments. Production search sources are restored byte for byte to main.
The five other measured optimizations remain selected for release.

The driver now covers81 timed cases and21 additional full-result receipts,
including single/multiple-match prefixes, vocabulary-wide prefixes, fuzzy
queries, overlap and repeated tokens. The allocation driver covers8 query/
option combinations, and its comparator verifies both query text and options.
These controls prevented a large exact-query improvement from hiding a common
multi-term regression.

## Research and proposed representations

Allocation avoidance in [1BRC experiments](https://curiouscoding.nl/posts/1brc/),
[compact metadata filtering](https://abseil.io/about/design/swisstables) and
[bounded Boolean state](https://codeforces.com/blog/entry/100910?locale=en&mobile=false)
motivated the experiments. No external implementation was copied. All candidates
kept API/index formats, scoring expressions and accumulation order; none added
a dependency or unsafe production code. Exact complete-output agreement was
necessary but did not establish acceptable performance.

| Attempt                                            | Reason for rejection                                                  | Retained evidence                                                                                                                                                                                                          |
| -------------------------------------------------- | --------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Plain two-element inline vector                    | ARM phrase+9.6%; exact requested traffic3.625 to5.286 MB.             | [Samples, patch and counters](results/2026-12-09-inline-facts-arm-pilot.json)                                                                                                                                              |
| Grouped facts in wider enum with Vec fallback      | x86 two-term+14.7% ranking and+4.5% materialization.                  | [Ranking](results/2026-12-09-packed-v1-ranking-x86-screening.json), [materialization](results/2026-12-09-packed-v1-materialization-x86-screening.json), [ARM](results/2026-12-09-packed-facts-arm-pilot.json)              |
| Exact-sized boxed slices                           | ARM phrase+27.0%.                                                     | [Patch, samples and counters](results/2026-12-09-exact-box-facts-rejected.json)                                                                                                                                            |
| Geometrically grown boxed slots                    | x86 two-term+7.9% in both drivers.                                    | [Ranking](results/2026-12-09-geometric-facts-ranking-x86-screening.json), [materialization](results/2026-12-09-geometric-facts-materialization-x86-screening.json), [ARM](results/2026-12-09-boxed-slots-arm-pilot.json)   |
| First typed dispatcher                             | ARM phrase+8.2%, vocabulary-wide prefix+9.4%.                         | [Patch and all samples](results/2026-12-09-typed-facts-v1-screening.json)                                                                                                                                                  |
| Second typed dispatcher                            | x86 two-term+19.3% ranking/+9.6% materialization despite exact-74.6%. | [x86](results/2026-12-09-typed-facts-v2-materialization-x86-rejected.json), [ARM](results/2026-12-09-typed-facts-v2-arm-screening.json)                                                                                    |
| Original equality and inline constructors          | x86 two-term+23.9% ranking/+29.2% materialization.                    | [Ranking](results/2026-12-09-typed-facts-v4-ranking-x86-rejected.json), [materialization](results/2026-12-09-typed-facts-v4-materialization-x86-rejected.json), [ARM](results/2026-12-09-typed-facts-v4-arm-rejected.json) |
| Narrow exact path with moved public entry          | Matched-main x86 two-term+12.9%.                                      | [x86](results/2026-12-09-exact-v5-main-matched-x86-screening.json), [two ARM phases](results/2026-12-09-exact-v5-arm-screening.json)                                                                                       |
| Original public entry with isolated compact scorer | Matched-main x86 two-term+20.4% ranking/+13.3% materialization.       | [Ranking](results/2026-12-09-exact-v6-ranking-x86-rejected.json), [materialization](results/2026-12-09-exact-v6-materialization-x86-rejected.json), [ARM](results/2026-12-09-exact-v6-arm-rejected.json)                   |

An intervening forced-inline attempt stopped at Clippy before native latency
measurement. Ordinary inline hints fixed that lint but did not remove the
observed multi-term penalty. No lint allowance or performance threshold was
relaxed. Early local receipts explicitly identify working-tree source patches;
clean Actions runs provide separate committed-revision evidence.

## Last prototype and matched-main results

The final prototype accepted only nonempty ASCII identifiers up to256 bytes
with fuzzy/prefix expansion disabled. A score and four field bits replaced
each per-document explanation vector. Winners reused the established formatters.
The original public entry and other query paths were retained; the compact
scorer was out of line.

[Run48180578817](https://github.com/ubugeeei-prod/ox-content/actions/runs/48180578817)
compared clean `cc99bfa3` with main `bb9a989a`, both package version3.14.0,
using independent targets and seven alternating rounds. These are complete
loaded Rust queries over generated indexes; indexing, NAPI decoding and site
builds are outside timing. All complete results matched.

| 50,000 documents, limit10 |      Base | Prototype | Change |
| ------------------------- | --------: | --------: | -----: |
| Exact                     |  5.456 ms |  1.103 ms | -79.8% |
| Two terms                 |  6.529 ms |  7.398 ms | +13.3% |
| Scoped                    |  1.910 ms |  1.892 ms |  -1.0% |
| Phrase                    | 13.830 ms | 13.785 ms |  -0.3% |
| Single-match prefix       |  6.950 ms |  6.772 ms |  -2.6% |
| Vocabulary-wide prefix    | 10.092 ms | 10.382 ms |  +2.9% |
| Fuzzy                     |  9.017 ms |  9.280 ms |  +2.9% |

The independent ranking driver also found the two-term regression
(9.261 to11.153 ms,+20.4%). The rejected prototype's separate10,000-document
profile reduced exact allocation requests10,270 to280 and requested bytes
3,624,774 to1,617,286. **Those prototype counters are not release results**
and are not RSS or retained memory. Removing allocations alone did not justify
shipping a regression in another common query.

## Measurement controls and limitations

Early screening used source-equivalent `5e8c97fd` at package version3.13.2.
Final incremental confirmation instead used current main at3.14.0 on both
sides. Those observations are retained separately rather than pooled.
No separately measured speedup is multiplied into a whole-wave claim.

[STABILIZER](https://people.cs.umass.edu/~emery/pubs/stabilizer-asplos13-draft.pdf)
discusses how layout can bias repeated measurements of individual binaries.
An additional ARM control compiled main at both checkout paths and compared
it with the prototype, using seven rounds of permuted process order. All102
complete outputs matched. Same-source two-term changed+0.3%; one wide-vocabulary
prefix control changed-13.8%. The candidate-versus-same-path two-term result
was+1.7% on ARM. Cargo artifact filenames were the same across these builds,
so differing crate-metadata identities were not established as a cause.

[Every control sample, binary hash, process order and driver](results/2026-12-09-search-layout-control-arm.json)
is retained. This does not isolate the cause of the x86 penalty, does not
implement STABILIZER's runtime randomization, and does not turn repeated runs
of one binary into independent layout samples. We reject the candidate rather
than inferring a favorable explanation for the negative controls.

The final source-identical main comparison checks the expanded measurement
harness; it is a control and is not reported as an optimization.
