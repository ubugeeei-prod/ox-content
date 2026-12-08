# Exact-term specialization experiments: rejected

This investigation independently evaluates allocation avoidance and compact hot state
from [1BRC experiments](https://curiouscoding.nl/posts/1brc/). It also follows
the bounded Boolean-state principle discussed in
[Codeforces' small techniques](https://codeforces.com/blog/entry/100910?locale=en&mobile=false).
**Decision: retain the existing production engine.** All prototypes in this
report are rejected; the merged change expands measurement coverage and
preserves the results. No per-query allocation reduction from these prototypes
is claimed for the release.

No implementation is copied. Public APIs, persisted indexes, scoring expressions
and floating-point accumulation order remain unchanged. No dependency or unsafe
production code is added.

## Last tested representation: not shipped

The last prototype fast path applied only when fuzzy and prefix expansion are disabled and
the query is a nonempty ASCII identifier of at most 256 bytes. The byte check
excludes query syntax and Unicode; the length cap bounds eligibility scanning
for arbitrarily large inputs. These are internal dispatch conditions, not new
API restrictions. Every other query follows the prior public search body at its original module
location, including its original tuple candidate, scoring helpers, formatter
and top-k function. The compact scorer is kept out of line so it does not expand
that general instruction stream. No generic fact-store trait or architecture-specific equality remains.

A compact per-document candidate contains only a score and four field bits.
The query term is shared by the whole operation. Score calculation and posting
traversal retain the exact original order. Only selected winners reconstruct
the established explanation candidate and use the existing metadata/snippet/
reason formatters. The compact ranking helper uses the same comparator and
selection crossover; the general ranking function is unchanged.

This narrower design follows repeated x86 regressions from trying to change
the general candidate. Those favorable and unfavorable measurements are kept
below rather than treating single-term gains as sufficient evidence.

## Validation

56 unit tests and the public result-parity integration test pass locally.
A frozen pre-specialization engine is compiled only as a test oracle. The new
differential test compares complete serialized results with that prior engine across all prefix/fuzzy combinations, ten limits and six
thresholds, including NaN and infinities. It covers ASCII identifiers, query
syntax, scopes, locale/version refinements, phrases, Unicode and the length
boundary. A separate sweep checks every ASCII byte at a token boundary.
The paired complete-query driver also verifies 81 timed and 21 additional
output receipts; Actions repeats tests, Clippy and seven alternating rounds.

## Rejected prototype allocation-request profile

The 10,000-document profile excludes indexing, warmup and serialization. Exact
query requests fall **10,270 to 280 (-97.3%)**, and requested-byte traffic falls
**3,624,774 to 1,617,286 (-55.4%)** against the already optimized five-change
baseline. The extra ten requests reconstruct explanation candidates for ten
winners. Multi-term, phrase, scoped, prefix and fuzzy control requests and bytes
are identical. Complete output values match on all eight profiling cases.
These are allocation requests and traffic, not RSS or retained memory. Latency
uses an executable without counting instrumentation.

The archived counters describe the rejected prototype. The shipped allocation
profile is measured separately on the restored production source.

## Rejected representations retained as evidence

| Attempt                                         | Observed limitation                                                                                    | Preserved evidence                                                                                                                                                                                                               |
| ----------------------------------------------- | ------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Plain two-element inline vector                 | Local phrase +9.6%; exact requested traffic increased from 3.625 to 5.286 MB.                          | [Samples, source patch and counters](results/2026-12-09-inline-facts-arm-pilot.json)                                                                                                                                             |
| Grouped facts in a wider enum with Vec fallback | x86 two-term +14.7% in ranking and +4.5% in materialization despite large single-term gains.           | [Ranking](results/2026-12-09-packed-v1-ranking-x86-screening.json), [materialization](results/2026-12-09-packed-v1-materialization-x86-screening.json), [local pilot](results/2026-12-09-packed-facts-arm-pilot.json)            |
| Exact-sized boxed slices                        | Reallocation on each extra term caused local phrase +27.0%.                                            | [Source patch, samples and counters](results/2026-12-09-exact-box-facts-rejected.json)                                                                                                                                           |
| Geometrically grown boxed slots                 | Both x86 drivers still showed two-term +7.9%.                                                          | [Ranking](results/2026-12-09-geometric-facts-ranking-x86-screening.json), [materialization](results/2026-12-09-geometric-facts-materialization-x86-screening.json), [local pilot](results/2026-12-09-boxed-slots-arm-pilot.json) |
| First typed dispatcher                          | Local phrase +8.2% and vocabulary-wide prefix +9.4%; refined metadata comparisons and iterator replay. | [Source patch, all samples and counters](results/2026-12-09-typed-facts-v1-screening.json)                                                                                                                                       |

The second typed candidate was rejected after
[x86 run 48170022544](https://github.com/ubugeeei-prod/ox-content/actions/runs/48170022544):
exact improved 74.6%, but two-term queries regressed 9.6% in materialization and
19.3% in ranking. Its [x86 samples](results/2026-12-09-typed-facts-v2-materialization-x86-rejected.json)
and [ARM pilot](results/2026-12-09-typed-facts-v2-arm-screening.json) remain available.

Restoring original equality and inlining constructors was also insufficient.
[Committed typed revision 96ed58b0](https://github.com/ubugeeei-prod/ox-content/actions/runs/48175921045)
improved x86 exact about 5x but regressed two-term queries **23.9% in ranking
and 29.2% in materialization**. Its [ARM receipt](results/2026-12-09-typed-facts-v4-arm-rejected.json),
[x86 ranking](results/2026-12-09-typed-facts-v4-ranking-x86-rejected.json) and
[x86 materialization](results/2026-12-09-typed-facts-v4-materialization-x86-rejected.json)
are retained. The intervening forced-inline attempt stopped at Clippy before
native timing; ordinary inline hints fixed lint but did not fix the regression.
The selected design therefore restores the complete general engine.

A fifth narrow experiment moved the public entry into a wrapper. Against
[current main at the same3.14.0 package version](https://github.com/ubugeeei-prod/ox-content/actions/runs/48178912211),
x86 exact improved79.8%, but two-term changed **+12.9%**.
[All matched-main x86 samples](results/2026-12-09-exact-v5-main-matched-x86-screening.json)
are retained. [Two ARM phases](results/2026-12-09-exact-v5-arm-screening.json)
using the earlier3.13.2-versioned baseline also showed wide-prefix k100 +10.0%
and+14.9%. Those measurements are not pooled with the new current-main baseline.
The latest experiment preserves the original public entry and isolates only
the compact scorer; final incremental confirmation uses main `bb9a989a`,
with both packages at3.14.0. No cause is inferred solely from source identity.

## Final rejection and source restoration

Keeping the original public entry and isolating the compact scorer did not
resolve the x86 multi-term penalty.
[Matched-main run48180578817](https://github.com/ubugeeei-prod/ox-content/actions/runs/48180578817)
compared `cc99bfa3` with main `bb9a989a`, both at3.14.0. The complete-query
materialization driver measured50,000-document exact k10 **5.456 to1.103 ms
(-79.8%)**, but two-term **6.529 to7.398 ms (+13.3%)**. The independent ranking
driver likewise measured two-term **9.261 to11.153 ms (+20.4%)**.
Every complete result matched, so correctness alone was insufficient to adopt it.

[All materialization samples](results/2026-12-09-exact-v6-materialization-x86-rejected.json),
[ranking samples](results/2026-12-09-exact-v6-ranking-x86-rejected.json) and
[ARM samples](results/2026-12-09-exact-v6-arm-rejected.json) remain available.
No causal claim about instruction layout follows merely from source similarity.
Production sources are restored byte for byte to main. The expanded81-case
driver,21 additional full-result receipts and8-query allocation controls remain
for future work. A source-identical comparison is retained as a control, not
reported as a speedup.
