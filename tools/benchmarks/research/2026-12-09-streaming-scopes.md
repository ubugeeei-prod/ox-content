# Stream search scope comparisons without materializing every path

The separate allocation profile for delayed ranking facts showed that scoped
queries still spent most allocation requests on eligibility checks. Following
[1BRC's byte-oriented processing approach](https://curiouscoding.nl/posts/1brc/),
this change handles proven ASCII inputs directly rather than building every
normalized directory prefix before comparing one requested scope.

The fast path checks the selected id/url and every requested scope for ASCII.
It streams nonempty source path segments, compares requested segments with
ASCII case folding, and requires an additional source segment for the document
name. Empty segments collapse only in the source path; requested scopes preserve
the original literal-empty-segment behavior. The existing full Unicode lowercase
path handles all non-ASCII inputs. Public scope-list generation is unchanged.

The public invariant is tested against the existing materialized-scope oracle:
142,286 cases cover exhaustive short paths, case variants, repeated/leading/
trailing slashes, multiple scopes, empty scopes, id-versus-URL priority, filename
exclusion, dotted-I/Kelvin Unicode folding, CJK and URL fallback.

## Local screening

Apple M2 Max, Rust 1.98.1, optimized bench profile, seven alternating rounds,
at least 100 ms per sample. Complete direct Rust queries use generated indexes
with repeated slashes and uppercase ASCII paths. Separate positive Unicode
fixtures exercise the original fallback. Index construction and JSON loading
are outside timing; all results include scoring, ranking, payloads and disposal.

| Fixture              | Query / limit        |      Base | Candidate | Speedup |
| -------------------- | -------------------- | --------: | --------: | ------: |
| ascii-scopes-1000    | scoped-k10           |  0.328 ms |  0.127 ms |   2.59x |
| ascii-scopes-1000    | multi-scopes-k10     |  0.628 ms |  0.424 ms |   1.48x |
| ascii-scopes-1000    | filter-only-k10      |  0.248 ms |  0.050 ms |   4.96x |
| ascii-scopes-1000    | unscoped-control-k10 |  0.371 ms |  0.369 ms |   1.01x |
| ascii-scopes-50000   | scoped-k10           | 16.394 ms |  6.092 ms |   2.69x |
| ascii-scopes-50000   | multi-scopes-k10     | 34.576 ms | 24.676 ms |   1.40x |
| ascii-scopes-50000   | filter-only-k10      | 12.209 ms |  2.475 ms |   4.93x |
| ascii-scopes-50000   | unscoped-control-k10 | 21.356 ms | 21.409 ms |   1.00x |
| unicode-scopes-50000 | scoped-k10           | 20.091 ms | 20.164 ms |   1.00x |
| unicode-scopes-50000 | multi-scopes-k10     | 39.001 ms | 39.618 ms |   0.98x |
| unicode-scopes-50000 | filter-only-k10      | 16.007 ms | 16.192 ms |   0.99x |
| unicode-scopes-50000 | unscoped-control-k10 | 21.085 ms | 21.002 ms |   1.00x |

All 48 complete serialized result sets match byte for byte, and every workload
returns nonempty results. Filter-only queries are real positive scope filters;
no speedup is credited to an empty-result shortcut. Unscoped and Unicode cases
are controls. The baseline predates the separate delayed-ranking-facts change,
so improvements must not be multiplied; Actions measures the current base.

[Every sample, source hash and output fingerprint](results/2026-12-09-scopes-arm-pilot.json)
is retained. The pilot explicitly identifies the uncommitted candidate.

## Reproduction

`search_scopes` accepts `OX_CONTENT_PERF_MILLIS` and `OX_CONTENT_PERF_OUTPUT`.
The paired `parser-perf` matrix copies the identical driver into the current
base, builds separate targets, compares complete outputs, runs focused tests
and Clippy, and alternates timing order over seven rounds.

## x86 Actions result

[Run 48153291665](https://github.com/ubugeeei-prod/ox-content/actions/runs/48153291665)
measured PR head `713ddc4b` as merge `9bb6aa89` against `6b52a378`, seven
alternating rounds on Ubuntu x86-64. All 48 complete outputs are byte-identical.

| ASCII index      | Query / limit    |      Base | Candidate | Change |
| ---------------- | ---------------- | --------: | --------: | -----: |
| 1,000 documents  | scoped-k10       |  0.274 ms |  0.150 ms | -45.3% |
| 1,000 documents  | filter-only-k10  |  0.177 ms |  0.066 ms | -62.4% |
| 50,000 documents | scoped-k10       | 17.966 ms | 15.583 ms | -13.3% |
| 50,000 documents | multi-scopes-k10 | 55.977 ms | 48.639 ms | -13.1% |
| 50,000 documents | filter-only-k10  | 11.713 ms |  5.652 ms | -51.7% |

The unchanged unscoped k10 controls varied +1.6% / +2.8% on ASCII IDs, and
-0.2% / -0.7% on Unicode IDs. Scoped Unicode controls varied -0.1% to -2.8%.
[All samples, environment and fingerprints](results/2026-12-09-scopes-x86.json)
retain controls as well as improved cases. This isolated result precedes
late materialization and partial selection. Final integrated performance is
measured directly instead of multiplying these independent ratios.
