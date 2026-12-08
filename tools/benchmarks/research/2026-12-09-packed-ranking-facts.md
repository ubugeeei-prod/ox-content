# Pack per-term ranking facts

The previous wave retains borrowed `(term, field, kind)` tuples. This follow-up
independently applies compact per-key metadata and allocation avoidance from
[1BRC experiments](https://curiouscoding.nl/posts/1brc/) and the compact-metadata
principle explained by [Abseil](https://abseil.io/about/design/swisstables).
It does not introduce a fixed vocabulary or copy either implementation.

For a single term, four fields and four match kinds form a 16-element Boolean
set. The low 16 bits of a `NonZeroU32` store those facts. Distinct terms remain in first-seen order, so
result matches retain their original order. A private two-variant enum holds one term inline or an unbounded boxed array
of term slots. An all-ones mask marks unused slots; real facts only use the
low 16 bits. The empty inline value uses that marker too. Slots grow geometrically
and stay in a used prefix. The nonzero type allows compiler-managed niche
layout without manually tagged pointers. Only returned documents
expand bits into the original owned reason strings and canonical field order.
Scoring and floating-point accumulation are unchanged. No dependency, unsafe
code, public API or serialized index format is added.

## Rejected plain inline vector

A two-element SmallVec removed most exact-query allocations and improved broad
queries by 12-19%, but increased 50,000-document phrase time from 13.761 to
15.085 ms (+9.6%). Exact requested-byte traffic rose from 3.625 to 5.286 MB.
This version is rejected. [All samples, source patch and counters](results/2026-12-09-inline-facts-arm-pilot.json)
are preserved, rather than retaining only its favorable rows.

## Initial packed-fact local pilot

Apple M2 Max, Rust 1.98.1, seven alternating rounds, 100 ms per sample,
independent targets. Baseline already includes ASCII tokenization, late
materialization, streaming scopes and partial selection. The same uninstrumented
complete-query driver is used on both revisions, with index preparation outside
timing. All 45 complete outputs are byte-identical.

| Generated index  | Query / limit |      Base |    Packed | Change |
| ---------------- | ------------- | --------: | --------: | -----: |
| 1,000 documents  | exact-k10     |  74.50 us |  43.04 us | -42.2% |
| 1,000 documents  | multi-k10     |  87.72 us |  79.99 us |  -8.8% |
| 50,000 documents | exact-k10     |  2.858 ms |  1.318 ms | -53.9% |
| 50,000 documents | multi-k10     |  3.467 ms |  3.033 ms | -12.5% |
| 50,000 documents | scoped-k10    |  1.616 ms |  1.223 ms | -24.3% |
| 50,000 documents | phrase-k10    | 13.860 ms | 12.906 ms |  -6.9% |

The 32-document two-term control changed +1.3%; the phrase control +0.2%.
Tiny narrow k10 controls changed -0.7% to -1.6%. These are native loaded-index
calls, not NAPI decoding, browser navigation or whole-site construction.
[All local samples and separate counters](results/2026-12-09-packed-facts-arm-pilot.json)
identify the working-tree pilot. Actions remeasures a committed revision before
adoption. Independent speedup ratios are not multiplied.

## Separate allocation-request profile

A different executable counts `System` requests over 10,000 documents, outside
index construction, warmup and output serialization. These are requests and
requested-byte traffic, not RSS or retained memory.

| Query                  | Base requests | Packed requests | Base requested bytes | Packed requested bytes |
| ---------------------- | ------------: | --------------: | -------------------: | ---------------------: |
| configuration          |        10,270 |             270 |            3,624,774 |              3,188,278 |
| configuration pipeline |        10,324 |          10,324 |            3,626,081 |              4,149,825 |
| phrase                 |        40,372 |          40,372 |            4,417,639 |              4,941,623 |
| scoped configuration   |         2,789 |             289 |              915,519 |                805,807 |

Single-term requests fall 97.4% and requested bytes 12.0%. Multi-term and phrase
requested traffic increases 14.4% / 11.9%, a measured tradeoff despite improved
latency. Complete counter-run results also match. Latency never uses this
instrumented allocator.

## Refinement from x86 screening

[Run 48158627703](https://github.com/ubugeeei-prod/ox-content/actions/runs/48158627703)
confirmed the initial packed version's single-term gain, but its wider vector
variant regressed the 50,000-document two-term query by 14.7% in the ranking
driver and 4.5% in the materialization driver. Both complete datasets are
retained: [ranking](results/2026-12-09-packed-v1-ranking-x86-screening.json),
[materialization](results/2026-12-09-packed-v1-materialization-x86-screening.json).
That representation is not adopted.

A compact two-variant enum with exact-sized boxed slices removed the width
penalty, but reallocating on each new term regressed local phrase latency 27.0%.
Its [source patch, counters and samples](results/2026-12-09-exact-box-facts-rejected.json)
are also retained. The final candidate reserves geometrically grown slots inside
the boxed array, marking unused slots in the existing mask instead of adding a
capacity word. All operations use safe Rust.

## Refined local pilot

The same M2 Max/Rust 1.98.1, seven alternating 100 ms rounds, independent targets
and identical driver on both revisions. In addition to 45 timed complete-query
receipts, 21 untimed receipts exercise prefix, fuzzy, combined matching,
term/phrase overlap, scoped typos and repeated tokens. All 66 outputs match.

| Generated index  | Query / limit |      Base |   Refined | Change |
| ---------------- | ------------- | --------: | --------: | -----: |
| 1,000 documents  | exact-k10     |  75.98 us |  46.16 us | -39.2% |
| 50,000 documents | exact-k10     |  2.919 ms |  1.457 ms | -50.1% |
| 50,000 documents | multi-k10     |  3.495 ms |  3.293 ms |  -5.8% |
| 50,000 documents | scoped-k10    |  1.652 ms |  1.254 ms | -24.1% |
| 50,000 documents | phrase-k10    | 13.359 ms | 13.246 ms |  -0.9% |

The 32-document two-term/phrase k10 controls changed +2.6% / +3.0%, about
0.6 / 1.0 microseconds. Narrow k10 controls changed -0.3% to -1.0%.
[All refined samples and separate counters](results/2026-12-09-boxed-slots-arm-pilot.json)
identify the working-tree source and identical copied driver.

Refined exact allocation requests remain 10,270 to 270 (-97.4%); requested
bytes fall from 3,624,774 to 2,664,054 (-26.5%). Two-term requested bytes are
3,626,081 to 3,625,601, and phrase bytes 4,417,639 to 4,417,399: the initial
multi-term byte-traffic increase is removed. These remain allocation requests
and requested-byte traffic, not RSS. Clean x86 measurements gate adoption.
