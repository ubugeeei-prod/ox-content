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
