# Core tuning research: structural masks and bounded edit distance

Baseline: `e64511df` (v3.13.1 plus the latest parser optimizations).

## Sources and applicability

| Source | Technique | Decision for Ox Content |
| --- | --- | --- |
| [ABC287 Ex, alternative accepted solution by yuto1115](https://atcoder.jp/contests/abc287/editorial/5634?lang=en) | Select only eligible elements with a bitset and `_Find_first`, avoiding repeated traversal of ineligible elements. | Try retaining all inline marker hits from each vector, selecting subsequent hits with trailing-zero count. The graph algorithm itself is not used. |
| [NyaanNyaan's Z algorithm implementation](https://github.com/NyaanNyaan/library/blob/master/string/z-algorithm.hpp), [Z algorithm explanation](https://cp-algorithms.com/string/z-function.html) | Preserve a previously established matching interval instead of comparing those characters again. | Reinforces scan-result reuse; do not add a full Z array because inline classification is a byte-set query, not prefix matching. |
| [DSU range painting](https://cp-algorithms.com/data_structures/disjoint_set_union.html#compress-jumps-along-a-segment--painting-subarrays-offline) | Skip already processed positions using successor links. | A possible follow-up for emphasis tombstones. Defer until profiles justify its extra index storage; ordinary short emphasis should not pay a DSU allocation. |
| [Langdale and Lemire, Parsing Gigabytes of JSON per Second](https://arxiv.org/html/1902.08318v4), section 3.1.4 | SIMD classification creates structural bitsets, then trailing-zero operations enumerate set bits. | Directly applicable to the existing exact nibble classifier. Retain one window rather than allocating an index for the whole document. |
| [Lemire, Scanning HTML at Tens of Gigabytes per Second on ARM Processors](https://arxiv.org/html/2503.01662v1) | Vector lookup classification, reductions, and first-match extraction. | The current NEON classifier already follows this family of techniques. Preserve its native four-bit-per-byte mask instead of adding a conversion to one-bit-per-byte. |
| [1BRC winning Java implementation by Thomas Wuerthinger](https://github.com/gunnarmorling/1brc/blob/main/src/main/java/dev/morling/onebrc/CalculateAverage_thomaswue.java) | Independent cursors, byte-level parsing, and lookup tables reduce loop dependencies and repeated setup. | Keep classification work outside per-token parsing. Parallel cursors cannot independently parse arbitrary Markdown because delimiter state crosses positions. |
| [Ragnar Groot Koerkamp's Rust 1BRC experiments](https://curiouscoding.nl/posts/1brc/) | Measure byte scanning, compact state, hashing and instruction-level parallelism; some apparently attractive optimizations regress. | Use alternating base/head measurements. Fixed station dictionaries, restricted numeric grammars and input-specific perfect hashes do not generalize to arbitrary UTF-8 Markdown. |

These are independent implementation ideas, not copied source implementations.

## Experiment

Previously each SIMD call selected its first marker and discarded other hits.
Dense markup therefore repeatedly loaded and classified overlapping 16/32-byte
windows. The candidate keeps that window's complete mask in the inline scanner.
Subsequent queries inside it select the next hit by shifting and counting trailing
zeros. A jump past the window uses the existing scanner. Rewinds remain valid
because the original mask is never destructively consumed, including overlapping
tail loads. Extension cursors keep their existing independent forward memo.

The cache occupies three machine words per inline scan, uses no heap allocation,
and adds no unsafe blocks. AVX2/SSSE3 detection and scalar/portable fallbacks are
unchanged. This is an experiment pending paired runtime evidence, not a speed
claim based on the number of instructions removed.

## Reproduction and acceptance

Add the `parser-perf` label to the pull request to run `.github/workflows/parser-perf.yml`.
Once the workflow is on the default branch, it also supports manual dispatch
with `base` set to a baseline commit. It builds one identical driver in separate base/head
target directories under the production bench profile (fat LTO, one codegen
unit), fetches shared real-world corpora once, then alternates base/head order
over seven rounds. Each timed operation creates a fresh arena; parsing errors
fail the run. The first round compares full AST debug output (including spans)
and HTML byte for byte outside measurement.

Fixtures cover plain and long prose, dense emphasis, code/link mixtures, entities,
Unicode, README, getting started, CHANGELOG, Vue docs, Vite docs, the Rust Book,
and the TypeScript handbook. Corpus revisions are captured by the existing
fetch script's manifest. Raw per-round TSVs, SHA-256 output fingerprints,
compiler/CPU metadata, and median comparisons are uploaded as an Actions
artifact. The comparison is scoped to parser and parse/render throughput; it
does not establish SSG build-time, JS-boundary or memory improvements.

Correctness checks cover every byte value, vector/tail boundaries, forward and
backward cached queries, and cross-window jumps. Existing CommonMark, GFM,
nesting, link and renderer tests remain required.

## Fuzzy search experiment

The optional native fuzzy search helper allocates two `Vec<char>` values and
full-width DP rows for every vocabulary candidate, even though the maximum
accepted edit distance is two.

[ABC386 F's official accepted solution](https://atcoder.jp/contests/abc386/editorial/11695)
computes only the diagonal band `|i-j| <= k`, reducing edit work from `O(nm)` to
`O(nk)`. [Ukkonen's 1985 paper](https://www.cs.helsinki.fi/u/ukkonen/InfCont85.PDF)
is the research foundation for threshold-bounded computation. The candidate
uses two seven-element stack rows: up to five active cells and two guards.
Equal prefixes and suffixes are removed before DP. ASCII pairs use byte slices
without allocation; non-ASCII pairs retain Unicode scalar-value comparisons.
The distance threshold is chosen from the original lengths, before trimming.

[Myers's 1999 bit-vector paper](https://www.gersteinlab.org/courses/452/09-spring/pdf/Myers.pdf)
is another promising option, but arbitrary Unicode and patterns longer than a
machine word require additional state and fallbacks. Start with the simpler
constant-width band, whose memory is independent of token length.

An independent full-matrix oracle exhaustively checks both ASCII and Unicode
alphabets through length six, all ordered pairs, and thresholds zero through
two. Additional cases cover insertions/deletions, long common affixes, emoji,
accents and combining characters. The paired search driver checks every term's
weight and the complete serialized search results, including scores, ordering,
snippets and metadata. It measures both the distance kernel and complete native
search queries over generated identifiers and shared documentation vocabulary.
This change does not alter the separate browser JavaScript search engine.

## Results

Pending the first paired Actions run. Retain the production change only if the
real-world comparisons support it without a material ordinary-prose regression.
