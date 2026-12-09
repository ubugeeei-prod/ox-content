# Selected performance wave: release evidence

Five production optimizations are selected. Browser fuzzy matching (#1663),
ASCII tokenization (#1665), delayed ranking materialization (#1666) and streaming
ASCII scopes (#1668) were included in v3.14.0. Top-k selection (#1664) is added
in v3.14.1. [The specialization study](2026-12-09-packed-ranking-facts.md) (#1669)
expands controls and retains rejected experiments; none of those prototype
implementations is shipped. The serde lockfile repair (#1670) is also included.

## Direct whole-wave comparison

[Actions run 48187152417](https://github.com/ubugeeei-prod/ox-content/actions/runs/48187152417)
compares released v3.13.2 (`1af11aa4`) directly with clean `76a7daa5`, containing
the five accepted production changes and non-yanked serde 1.0.230. The latter
is a measurement-only merge of the validated changes. Release version metadata
advances to 3.14.1; performance source files remain equivalent. Individual PR
ratios are not multiplied.

All six native jobs and the browser job passed. Each native job builds base/
head in independent targets, uses the same driver and pinned corpus, measures
seven alternating rounds of at least 150 ms per case, and compares complete
serialized results. Compiler, CPU, source revisions, corpus pins, all samples
and output fingerprints are retained in the linked receipts.

## Complete loaded native search

Generated indexes contain 32, 1,000 or 50,000 documents with a shared real Markdown
seed. These are complete Rust search calls, including returned metadata, reasons,
snippets and disposal. Index construction, NAPI JSON decoding, browser loading
and whole-site builds are outside this query timing. This is not a measured
50,000-page production site. The expanded driver covers 81 timed workloads and
21 additional result receipts; every complete output matches.

| 50,000 documents, limit 10 |   v3.13.2 | Selected wave | Speedup |
| -------------------------- | --------: | ------------: | ------: |
| Exact                      | 29.894 ms |      5.352 ms |   5.59x |
| Two terms                  | 36.585 ms |      6.390 ms |   5.73x |
| Scoped                     |  9.777 ms |      1.832 ms |   5.34x |
| Phrase                     | 54.095 ms |     13.661 ms |   3.96x |
| Single-match prefix        | 25.113 ms |      6.920 ms |   3.63x |
| Two-match prefix           | 34.919 ms |      7.766 ms |   4.50x |
| Vocabulary-wide prefix     | 33.902 ms |     10.049 ms |   3.37x |
| Fuzzy                      | 27.363 ms |      9.188 ms |   2.98x |

[All 81 materialization cases](results/2026-12-09-final-materialization-x86.json)
are the primary complete-query surface. The independent
[ranking driver](results/2026-12-09-final-ranking-x86.json) measured exact k10
25.842 to 4.338 ms and two-term 31.352 to 4.887 ms on a different runner; those
samples are retained separately, not pooled with the table. Small controls
and all limits remain in the receipts rather than selecting only broad wins.

## Index construction and Unicode controls

| Native fixture | v3.13.2 build | Selected build | Time change |
| -------------- | ------------: | -------------: | ----------: |
| ascii-docs     |      5.856 ms |       3.708 ms |      -36.7% |
| identifiers    |      0.821 ms |       0.399 ms |      -51.4% |
| unicode        |      1.592 ms |       1.581 ms |       -0.7% |
| mixed-tail     |      5.898 ms |       3.720 ms |      -36.9% |

[All tokenizer/query-tokenizer/build-index samples](results/2026-12-09-final-tokenization-x86.json)
include the mixed and Unicode fallback controls. Unicode query tokenization
changed +1.7%; Unicode index building changed -0.7%. These are native builder
calls, not NAPI input conversion or complete SSG generation.

## Loaded generated JavaScript

Node 26.14.0 on Ubuntu x86-64/AMD EPYC 7763. Documentation uses all four pinned
OSS corpora: 862 documents, 28,359 terms and four queries. The identifier fixture
uses 100 documents, 10,000 terms and two queries. Seven alternating rounds measure
the actual legacy Rust-generated and rich Vite-generated runtime templates.
Complete query batches include tokenization, fuzzy matching, scoring, sorting
and snippets; index construction, download, DOM and navigation are excluded.

| Generated runtime | Complete query batch |   v3.13.2 | Selected wave | Speedup |
| ----------------- | -------------------- | --------: | ------------: | ------: |
| rust              | identifiers          | 95.957 ms |      7.515 ms |  12.77x |
| rust              | documentation        | 55.837 ms |     30.513 ms |   1.83x |
| vite              | identifiers          | 92.839 ms |      7.785 ms |  11.93x |
| vite              | documentation        | 55.481 ms |     30.077 ms |   1.84x |

[Every JS sample, runtime source hash and complete-output fingerprint](results/2026-12-09-final-browser-x86.json)
and [the pinned corpora](results/2026-12-09-final-browser-corpus.json) are retained.
The faster distance-only kernel is reported separately in the JSON and is not
presented as an application speedup.

## Separate allocation instrumentation

[Run 48187157231](https://github.com/ubugeeei-prod/ox-content/actions/runs/48187157231)
profiles 10,000 generated documents. Indexing, warmup and output serialization
are excluded. These are allocation requests and requested-byte traffic, not
RSS or retained memory. Latency comes from separate uninstrumented binaries.

| Query / options            | Base requests | Selected requests | Request change | Base requested bytes | Selected requested bytes |
| -------------------------- | ------------: | ----------------: | -------------: | -------------------: | -----------------------: |
| `configuration`            |        70,221 |            10,270 |         -85.4% |            9,378,622 |                3,624,878 |
| `configuration pipeline`   |       110,245 |            10,324 |         -90.6% |           10,019,369 |                3,626,185 |
| `"configuration pipeline"` |       180,253 |            40,372 |         -77.6% |           11,709,727 |                4,417,743 |
| `@guide configuration`     |        67,730 |             2,789 |         -95.9% |            4,120,485 |                  915,607 |
| `configuratoin (fuzzy)`    |        70,221 |            10,270 |         -85.4% |            9,378,622 |                3,624,878 |
| `configur (prefix)`        |        80,220 |            10,279 |         -87.2% |           10,018,576 |                3,625,472 |
| `rareword (prefix)`        |        70,220 |            10,269 |         -85.4% |            9,378,566 |                3,624,822 |
| `configuration (fuzzy)`    |        70,221 |            10,270 |         -85.4% |            9,378,622 |                3,624,878 |

[Full counters, result values, environment and fingerprint](results/2026-12-09-final-allocations-x86.json)
are preserved. The rejected prototype’s 280-request figure is deliberately
absent from the release table.

## Existing controls, research and public-consumer reproduction

[Parser](results/2026-12-09-final-parser-x86.json),
[native fuzzy fixtures](results/2026-12-09-final-search-x86.json) and
[scope cases](results/2026-12-09-final-scopes-x86.json) remain part of the same
successful workflow. Their complete samples include small and non-target cases.

The [source catalog and adoption decisions](2026-12-09-next-wave.md) cover
competitive-programming editorials, 1BRC implementations, bounded edit distance,
selection, late materialization, SIMD/index layouts, compression, pruning and
measurement bias. Techniques requiring changed query semantics or a new public
index format are screened rather than silently substituted.

After publication, `tools/benchmarks/search-runtime/published.mjs` compares two
fresh npm consumers, verifying complete index/search values before timing. Its
native calls include NAPI input/output conversion and JSON deserialization; its
generated-JS case uses the module emitted by the published NAPI package.

```sh
node tools/benchmarks/search-runtime/published.mjs /tmp/ox-content-release-3.13.2-consumer 3.13.2 /tmp/ox-content-release-3.14.1-consumer 3.14.1 /tmp/published-search-comparison.json
```

The public-consumer results are a separate surface. They must not be inferred
from the loaded-Rust or loaded-JS ratios above. Registry, native CLI and editor
acceptance receipts are recorded after publication.
