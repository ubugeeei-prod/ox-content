# Pack per-term ranking facts

The previous wave retains borrowed `(term, field, kind)` tuples. This follow-up
independently applies compact per-key metadata and allocation avoidance from
[1BRC experiments](https://curiouscoding.nl/posts/1brc/) and the compact-metadata
principle explained by [Abseil](https://abseil.io/about/design/swisstables).
It does not introduce a fixed vocabulary or copy either implementation.

For a single term, four fields and four match kinds form a 16-element Boolean
set. A `u16` stores those facts. Distinct terms remain in first-seen order, so
result matches retain their original order. A private enum holds zero terms,
one term inline, or an unbounded vector of terms. Only returned documents
expand bits into the original owned reason strings and canonical field order.
Scoring and floating-point accumulation are unchanged. No dependency, unsafe
code, public API or serialized index format is added.

## Rejected plain inline vector

A two-element SmallVec removed most exact-query allocations and improved broad
queries by 12-19%, but increased 50,000-document phrase time from 13.761 to
15.085 ms (+9.6%). Exact requested-byte traffic rose from 3.625 to 5.286 MB.
This version is rejected. [All samples, source patch and counters](results/2026-12-09-inline-facts-arm-pilot.json)
are preserved, rather than retaining only its favorable rows.

## Packed-fact local pilot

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
