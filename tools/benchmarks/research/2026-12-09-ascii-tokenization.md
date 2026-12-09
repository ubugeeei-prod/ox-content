# ASCII search tokenization

[Ragnar Groot Koerkamp's 1BRC experiments](https://curiouscoding.nl/posts/1brc/)
show the value of processing bytes and removing hot-loop allocation.
[Keiser and Lemire's UTF-8 work](https://arxiv.org/html/2010.03090v6) explains why
wide ASCII detection can cheaply select a simpler path. This tokenizer already
receives valid Rust strings; it does not need another UTF-8 validator.

When an input is ASCII, the candidate scans source byte ranges, creates each
normalized retained token once, and rejects already-lowercase stopwords before
allocating. Index and query tokenization retain their different minimum lengths
and stopword rules. Any non-ASCII input uses the unchanged Unicode/CJK path.
No unsafe code or dependency is added.

The oracle checks both public behaviors for all 16,384 ASCII boundary pairs,
stopword case variants, accents, combining characters, emoji, CJK, and long
ASCII prefixes/suffixes around non-ASCII text.

## Local screening

Apple M2 Max, Rust 1.98.1, optimized bench profile, seven alternating rounds,
at least 100 ms per sample. The ASCII fixture is 201,326 bytes of actual
repository documentation whose complete files are ASCII. Identifiers are
synthetic; Unicode is an explicit mixed-script control. `mixed-tail` appends
Japanese to the ASCII fixture. Complete index construction operates on shared
eight-line documents and includes cloning inputs and dropping the result.

| Fixture     | Operation    |     Base | Candidate | Speedup |
| ----------- | ------------ | -------: | --------: | ------: |
| ascii-docs  | index-tokens | 3.698 ms |  1.600 ms |   2.31x |
| ascii-docs  | query-tokens | 3.736 ms |  1.489 ms |   2.51x |
| ascii-docs  | build-index  | 6.603 ms |  4.407 ms |   1.50x |
| identifiers | index-tokens | 0.623 ms |  0.129 ms |   4.83x |
| identifiers | query-tokens | 0.617 ms |  0.118 ms |   5.21x |
| identifiers | build-index  | 0.948 ms |  0.459 ms |   2.07x |
| unicode     | index-tokens | 1.396 ms |  1.397 ms |   1.00x |
| unicode     | query-tokens | 1.408 ms |  1.408 ms |   1.00x |
| unicode     | build-index  | 1.967 ms |  1.953 ms |   1.01x |
| mixed-tail  | index-tokens | 3.703 ms |  3.710 ms |   1.00x |
| mixed-tail  | query-tokens | 3.747 ms |  3.735 ms |   1.00x |
| mixed-tail  | build-index  | 6.598 ms |  4.416 ms |   1.49x |

The large query-token rows measure tokenization throughput, not interactive
keystroke latency. Unicode kernel time is essentially flat. The mixed-tail
whole-text kernel takes the unchanged Unicode fallback, while its index build
still benefits because most individual document chunks are ASCII.

All token arrays and complete serialized indexes were byte-identical.
[Raw samples and output fingerprints](results/2026-12-09-tokenization-arm-pilot.json)
identify the uncommitted pilot source explicitly.

## Reproduction

Run the `search_tokenization` bench with `OX_CONTENT_PERF_OUTPUT` to capture
both token arrays and serialized indexes. `OX_CONTENT_PERF_MILLIS` controls each
sample duration; base/head must use the same `OX_CONTENT_PERF_FIXTURES` root.
The paired Actions matrix repeats the experiment with independent build targets,
seven alternating rounds, focused tests and Clippy.

## Guard refinement from x86 screening

[Initial x86 screening](results/2026-12-09-tokenization-x86-screening.json),
[Actions run 48145314080](https://github.com/ubugeeei-prod/ox-content/actions/runs/48145314080),
confirmed a 31.1% documentation index-build reduction but showed a 4.2%
mixed-tail index-tokenization regression. The candidate now checks small byte
samples at both ends before the full ASCII predicate on long inputs. A negative
sample selects the original Unicode path immediately; positive samples still
require full validation, so non-ASCII in the middle cannot enter the byte path.
A position sweep injects Unicode at every byte offset into an ASCII string.
The refined revision is remeasured in Actions before adoption.

## Refined x86 Actions result

[Actions run 48149857071](https://github.com/ubugeeei-prod/ox-content/actions/runs/48149857071)
measured PR head `9e79558a` as synthetic merge `3a8e8938` against `9ad4a869`,
using Rust stable on an x86-64 Ubuntu runner and seven alternating rounds.

| Fixture             | Operation            |     Base | Candidate | Change |
| ------------------- | -------------------- | -------: | --------: | -----: |
| ASCII documentation | index tokens         | 4.130 ms |  1.727 ms | -58.2% |
| ASCII documentation | complete index build | 7.350 ms |  4.617 ms | -37.2% |
| Identifiers         | complete index build | 1.113 ms |  0.517 ms | -53.6% |
| Unicode             | complete index build | 2.176 ms |  2.136 ms |  -1.8% |

The mixed-tail tokenizer control changed by +0.1% / +0.2%, removing the
initial 4.2% regression. Complete token and serialized-index receipts remain
identical. [All seven samples and environment](results/2026-12-09-tokenization-x86.json)
are retained, including the exact measured and PR revisions.

An unrelated Native CLI lint check on this head reported 20.803 ms versus
26.210 ms (+26.0%). Its linter, parser, allocator, AST, dependency lock and
workspace manifest have no diff against the measured base; search is absent
from that bench's dependency build. Allocation requests and requested bytes
were identical. The failure is retained in
[its original receipt](results/2026-12-09-tokenization-lint-screening.json);
the unchanged gate is rerun rather than relaxed.
