# Changelog

## [3.16.4] - 2026-12-23

### Bug Fixes

- prevent like button hover clipping (#1707) _(affects: crates: ox_content_ssg)_

## [3.16.3] - 2026-12-23

### Bug Fixes

- satisfy X syndication request requirements (#1705) _(affects: npm: @ox-content/vite-plugin; ci, docs, tooling, workspace metadata)_

## [3.16.2] - 2026-12-22

### Bug Fixes

- forward every media option from transformAllPlugins (#1703) _(affects: npm: @ox-content/vite-plugin)_
- list pages once per term and order undated items (#1702) _(affects: npm: @ox-content/vite-plugin)_
- slug anchors with the renderer's heading id rule (#1701) _(affects: crates: ox_content_transform)_
- leave backslash-escaped image, wiki and NotByAI syntax as text (#1700) _(affects: crates: ox_content_transform)_
- keep stray backticks and angle brackets from hiding later links (#1699) _(affects: crates: ox_content_transform)_
- read entity-escaped HTML feed summaries as text and survive bad references (#1697) _(affects: npm: @ox-content/vite-plugin)_
- cache Vite's base64url-hashed assets in the offline service worker (#1696) _(affects: npm: @ox-content/vite-plugin)_
- skip directives inside fenced code and size the fence to the import (#1695) _(affects: crates: ox_content_transform)_
- resolve watch URLs whose v parameter is not first and decode attribute values (#1692) _(affects: crates: ox_content_parser, ox_content_transform)_
- apply text features to nested list items and paragraph continuations (#1691) _(affects: crates: ox_content_transform)_
- keep attribute syntax written inside code spans literal (#1694) _(affects: crates: ox_content_transform)_
- report bracketed non-ASCII dates instead of panicking (#1693) _(affects: crates: ox_content_transform)_

### Performance

- build i18n page lookups once per build instead of per page (#1698) _(affects: npm: @ox-content/vite-plugin)_

## [3.16.1] - 2026-12-21

### Bug Fixes

- keep post details when X syndication is unavailable _(affects: npm: @ox-content/vite-plugin; docs)_
- make macOS dynamic libraries relocatable _(affects: crates: ox_content_ffi; tooling)_

## [3.16.0] - 2026-12-17

### Features

- opt into Accept negotiation, visual Markdown editing and reviewed GitHub draft PRs independently _(affects: npm: @ox-content/vite-plugin)_
- expose transformation, incremental editing, streaming and search via the C ABI _(affects: crates: ox_content_ffi, ox_content_incremental)_
- patch edited paragraphs and reset completed streams _(affects: crates: ox_content_incremental, ox_content_renderer)_
- ship a C ABI and a virtualized GPUI Markdown reader _(affects: crates: ox_content_ffi; ci, docs, tooling, workspace metadata)_

### Bug Fixes

- keep entry page links inside documentation snapshots _(affects: npm: @ox-content/vite-plugin)_
- keep the docs Vite config within the line limit _(affects: docs)_
- provide Japanese fonts and UTF-8 metadata for link previews _(affects: ci, docs, tooling)_
- follow the current package version and install stable releases _(affects: docs, tooling)_
- highlight MDX blocks by the grammar each part belongs to _(affects: crates: ox_content_highlight; docs)_

### Performance

- pack search postings as integer pairs, rank contiguous CJK text and scroll keyboard selections into view _(affects: crates: ox_content_search, ox_content_ssg, ox_content_napi; npm: @ox-content/vite-plugin, @ox-content/napi)_
- return HTML directly and batch large tables of contents _(affects: crates: ox_content_wasm; tooling)_
- reduce index copies and reuse decoded indexes and prefix buckets _(affects: crates: ox_content_napi, ox_content_search; npm: @ox-content/napi, @ox-content/vite-plugin; tooling)_
- read, parse and tokenize documents in parallel (#1678) _(affects: crates: ox_content_search; workspace metadata)_
- render the sidebar once per page batch (#1677) _(affects: crates: ox_content_napi, ox_content_ssg; npm: @ox-content/napi)_
- skip the MDX metadata walk for documents parsed without MDX (#1676) _(affects: crates: ox_content_transform)_
- splice highlighted blocks without parsing color spans, reuse the highlighter (#1675) _(affects: crates: ox_content_highlight, ox_content_transform)_

### Documentation

- point the archived guide at the v1 benchmarks and playground example _(affects: docs)_
- publish the v1.1.0 archive alongside v2.90.0 and label the 3.0 release history _(affects: docs)_

## [3.15.0] - 2026-12-09

### Features

- add file-based page routing (#1672) _(affects: npm: @ox-content/vite-plugin; docs, tooling)_

### Performance

- look for CR in fenced code bodies with the vector memchr _(affects: crates: ox_content_parser)_

## [3.14.1] - 2026-12-08

### Performance

- Native search selects the requested top candidates before sorting, preserving scores, ties and complete result values while avoiding work on discarded candidates (#1664).

### Bug Fixes

- Refresh the three yanked serde 1.0.229 lockfile entries to non-yanked 1.0.230 so the existing dependency policy and reproducible builds pass (#1670).

### Documentation

- Record the performance research, accepted optimizations, expanded query controls and rejected specialization measurements (#1669).

## [3.14.0] - 2026-12-08

### Features

- repair grammar queries and bundle 31 more languages _(affects: crates: ox_content_highlight; npm: @ox-content/vite-plugin; docs, workspace metadata)_

### Bug Fixes

- hold every syntax color to WCAG AA where it is painted _(affects: npm: @ox-content/theme-color-arctic, @ox-content/theme-color-ayu, @ox-content/theme-color-cacao, @ox-content/theme-color-catppuccin, @ox-content/theme-color-commander, @ox-content/theme-color-coral, @ox-content/theme-color-dracula, @ox-content/theme-color-emerald (+39 more); docs, tooling)_
- keep code blocks whole on every device, preset and state _(affects: crates: ox_content_renderer, ox_content_ssg; npm: @ox-content/theme-noir, @ox-content/theme-receipt, @ox-content/vite-plugin; docs, tooling)_

### Performance

- Add byte-range ASCII tokenization while preserving the Unicode path (#1665).
- Delay owned ranking explanations until the returned winners are known (#1666).
- Stream ASCII scope matching without constructing normalized temporary strings (#1668).
- bound browser fuzzy matching and reuse scratch rows (#1663) _(affects: crates: ox_content_napi, ox_content_search; npm: @ox-content/napi, @ox-content/vite-plugin; ci, tooling)_

## [3.13.2] - 2026-12-08

### Performance

- bound fuzzy edit work and avoid ASCII allocations (#1660) _(affects: crates: ox_content_parser, ox_content_search; ci, tooling)_
- jump between ] with memchr when gating the definition pre-pass (#1656) _(affects: crates: ox_content_parser)_
- answer candidate-free blocks before the exact autolink gate scan (#1655) _(affects: crates: ox_content_parser)_
- trim ASCII edges byte-wise before falling back to str trims (#1652) _(affects: crates: ox_content_parser)_

## [3.13.1] - 2026-12-08

### Bug Fixes

- polish every skin preset on phones (#1657) _(affects: crates: ox_content_ssg; npm: @ox-content/theme-analog-film, @ox-content/theme-atlas, @ox-content/theme-aurora, @ox-content/theme-bauhaus, @ox-content/theme-blueprint, @ox-content/theme-blur-glass, @ox-content/theme-brutalist, @ox-content/theme-clay (+20 more); tooling)_

## [3.13.0] - 2026-12-08

### Features

- let manuscript's small caps be turned off with a token (#1640) _(affects: npm: @ox-content/theme-manuscript; docs, tooling)_

### Performance

- answer the autolink gate inside the text escaper (#1646) _(affects: crates: ox_content_renderer)_

## [3.12.2] - 2026-12-08

### Bug Fixes

- point SSG search results at generated page files (#1650) _(affects: crates: ox_content_napi, ox_content_search; npm: @ox-content/napi, @ox-content/vite-plugin; docs)_
- keep manuscript, swiss, ledger and kiosk rails below the header (#1639) _(affects: npm: @ox-content/theme-kiosk, @ox-content/theme-ledger, @ox-content/theme-manuscript, @ox-content/theme-swiss; tooling)_
- show one entry hero image per color scheme (#1638) _(affects: crates: ox_content_ssg; docs)_

### Performance

- find list item line ends with the vector memchr (#1649) _(affects: crates: ox_content_parser)_
- keep render_node a frameless jump table (#1644) _(affects: crates: ox_content_renderer)_
- normalize short ASCII reference labels on the stack (#1645) _(affects: crates: ox_content_parser)_
- search two-byte pre-pass needles with paired vector compares (#1643) _(affects: crates: ox_content_parser)_
- force the short-string word load inline (#1641) _(affects: crates: ox_content_renderer)_
- test the GFM autolink pre-flight with paired vector compares (#1635) _(affects: crates: ox_content_parser)_
- slugify ASCII heading text with a table and unconditional stores (#1642) _(affects: crates: ox_content_renderer)_
- find definition candidates from their closers (#1637) _(affects: crates: ox_content_parser)_
- escape short strings and vector tails with store-then-advance steps (#1636) _(affects: crates: ox_content_renderer)_

## [3.12.1] - 2026-12-07

### Bug Fixes

- keep emphasis delimiters inside GFM autolinks (#1633) _(affects: crates: ox_content_parser; ci)_
- update serde_json to 1.0.157 for RUSTSEC-2026-0649 (#1631) _(affects: workspace metadata)_

### Performance

- classify and copy escaped text in one vector pass (#1630) _(affects: crates: ox_content_renderer)_
- skip plain bytes in link scans with vector compares (#1628) _(affects: crates: ox_content_parser)_
- test the default autolink gate with fixed-needle vector compares (#1629) _(affects: crates: ox_content_renderer)_

## [3.12.0] - 2026-12-07

### Features

- component <script> blocks and per-import island hydration (#1626) _(affects: crates: ox_content_napi, ox_content_renderer, ox_content_transform; npm: @ox-content/napi, @ox-content/vite-plugin, @ox-content/vite-plugin-react, @ox-content/vite-plugin-solid, @ox-content/vite-plugin-svelte, @ox-content/vite-plugin-vue; docs)_

## [3.11.2] - 2026-12-07

### Bug Fixes

- lay skin features out as a grid instead of stacked boxes (#1624) _(affects: npm: @ox-content/theme-analog-film, @ox-content/theme-atlas, @ox-content/theme-aurora, @ox-content/theme-bauhaus, @ox-content/theme-blueprint, @ox-content/theme-blur-glass, @ox-content/theme-brutalist, @ox-content/theme-clay (+19 more); tooling)_

## [3.11.1] - 2026-12-07

### Documentation

- match the theme gallery and OG viewer to the restyled docs (#1621) _(affects: npm: @ox-content/vite-plugin; docs, tooling)_

## [3.11.0] - 2026-12-07

### Bug Fixes

- drop the focus ring on the search modal's input (#1609) _(affects: crates: ox_content_ssg)_
- prepare browser libraries in Workers Builds (#1614) _(affects: docs, tooling)_
- simplify links and repair mobile navigation (#1612) _(affects: crates: ox_content_ssg; npm: @ox-content/vite-plugin; docs)_

### Documentation

- clarify first-time GitHub authorization (#1613) _(affects: docs)_
- draw OG cards to match the restyled site (#1611) _(affects: docs)_
- restyle the docs site — monochrome palette, seamless chrome, Inter type and motion (#1608) _(affects: docs)_

## [3.10.2] - 2026-11-26

### Bug Fixes

- assorted edge cases across transforms, framework plugins and editor tooling (#1601) _(affects: crates: ox_content_lsp, ox_content_parser, ox_content_renderer, ox_content_ssg, ox_content_transform; npm: @ox-content/code-play, @ox-content/vite-plugin, @ox-content/vite-plugin-react, @ox-content/vite-plugin-solid, @ox-content/vite-plugin-svelte, @ox-content/vite-plugin-vue, vscode-ox-content)_

### Refactoring

- table-drive the sanitizer's attribute checks (#1600) _(affects: crates: ox_content_transform; docs)_

## [3.10.1] - 2026-11-26

### Performance

- keep nested and unclosed markup linear (#1598) _(affects: crates: ox_content_parser)_

## [3.10.0] - 2026-11-24

### Features

- add Hono JSX integration (#1591) _(affects: npm: @ox-content/vite-plugin, @ox-content/vite-plugin-hono; ci, docs, tooling, workspace metadata)_

### Bug Fixes

- install pinned Rust components before parallel test tasks (#1594) _(affects: ci)_
- leave query-bearing Markdown imports such as ?raw to Vite (#1593) _(affects: npm: @ox-content/unplugin, @ox-content/vite-plugin, @ox-content/vite-plugin-react, @ox-content/vite-plugin-solid, @ox-content/vite-plugin-svelte, @ox-content/vite-plugin-vue)_

## [3.9.0] - 2026-11-22

### Bug Fixes

- preserve language coverage and theme Highlights tokens (#1584) _(affects: npm: @ox-content/vite-plugin; docs, tooling)_
- preserve member examples and show declaration examples first (#1585) _(affects: crates: ox_content_docs, ox_content_napi, ox_content_profile_cli; npm: @ox-content/napi, @ox-content/vite-plugin; docs)_
- render descriptions and remarks as block sections (#1583) _(affects: crates: ox_content_docs, ox_content_parser; docs, workspace metadata)_

## [3.8.3] - 2026-11-18

### Bug Fixes

- mark oxct entrypoint executable (#1577) _(affects: npm: @ox-content/vite-plugin)_
- extract call and construct signatures from interfaces and type literals (#1576) _(affects: crates: ox_content_docs, ox_content_napi; npm: @ox-content/napi, @ox-content/vite-plugin)_

### Performance

- reduce common-path parser overhead (#1575) _(affects: crates: ox_content_allocator, ox_content_parser, ox_content_renderer; tooling)_

## [3.8.2] - 2026-11-01

## [3.8.1] - 2026-11-01

### Bug Fixes

- update ox_jsdoc to v0.1.1 (#1557) _(affects: workspace metadata)_

## [3.8.0] - 2026-11-01

### Features

- add an opt-in Pierre Highlights backend (#1554) _(affects: npm: @ox-content/vite-plugin; docs, tooling, workspace metadata)_

### Bug Fixes

- keep plain code keyboard-scrollable (#1555) _(affects: npm: @ox-content/vite-plugin)_

## [3.7.3] - 2026-10-31

### Performance

- defer unused Markdown runtime (#1552) _(affects: npm: @ox-content/vite-plugin; tooling)_

## [3.7.2] - 2026-10-31

### Performance

- initialize build loader only when needed (#1550) _(affects: npm: @ox-content/vite-plugin; tooling)_

## [3.7.1] - 2026-10-31

### Performance

- skip unused byte HTML decoding (#1548) _(affects: npm: @ox-content/vite-plugin; tooling)_

## [3.7.0] - 2026-10-31

### Features

- add a standalone custom-host renderer (#1546) _(affects: npm: @ox-content/vite-plugin; docs, tooling)_

## [3.6.0] - 2026-10-31

### Features

- expose lazy generated HTML trees (#1544) _(affects: npm: @ox-content/vite-plugin; docs, tooling, workspace metadata)_

## [3.5.2] - 2026-10-31

### Performance

- defer unused module generation in custom hosts (#1542) _(affects: npm: @ox-content/vite-plugin; tooling)_

## [3.5.1] - 2026-10-31

### Bug Fixes

- fail fast on Open VSX trust configuration errors (#1539) _(affects: docs, tooling)_

### Performance

- reduce redundant build and markdown work (#1540) _(affects: npm: @ox-content/vite-plugin; tooling)_

## [3.5.0] - 2026-10-30

### Features

- support Takumi OG images across framework templates (#1536) _(affects: npm: @ox-content/vite-plugin; ci, docs, tooling, workspace metadata)_

## [3.4.3] - 2026-10-30

### Performance

- scope large generated navigation (#1534) _(affects: crates: ox_content_napi, ox_content_ssg; npm: @ox-content/napi, @ox-content/vite-plugin; tooling)_
- stream native SSG asset extraction (#1533) _(affects: crates: ox_content_napi, ox_content_ssg; npm: @ox-content/napi, @ox-content/vite-plugin)_
- skip asset extraction for pre-bundled hosts (#1532) _(affects: npm: @ox-content/vite-plugin; docs, tooling)_

## [3.4.2] - 2026-10-30

### Performance

- accelerate large custom host output (#1530) _(affects: crates: ox_content_ssg; tooling)_

## [3.4.1] - 2026-10-30

### Bug Fixes

- update dependencies for security advisories (#1527) _(affects: npm: @ox-content/vite-plugin; tooling, workspace metadata)_

### Performance

- scale collection queries and theme rendering (#1528) _(affects: crates: ox_content_napi; npm: @ox-content/napi, @ox-content/vite-plugin; ci, tooling, workspace metadata)_

## [3.4.0] - 2026-10-20

### Features

- expose the renderer sanitize option (#1518) _(affects: crates: ox_content_wasm; docs)_

## [3.3.3] - 2026-10-18

### Bug Fixes

- prioritize mobile language navigation and restore dev updates (#1512) _(affects: crates: ox_content_ssg; npm: @ox-content/vite-plugin; docs)_

## [3.3.2] - 2026-10-16

### Features

- open tablet navigation from the header (#1510) _(affects: crates: ox_content_ssg; npm: @ox-content/vite-plugin; docs)_

## [3.3.1] - 2026-10-16

### Bug Fixes

- point the header logo at the localized home (#1508) _(affects: npm: @ox-content/vite-plugin)_

## [3.3.0] - 2026-10-14

### Features

- release patches from vX.Y.x maintenance lines (#1494) _(affects: ci, docs, tooling)_
- add native markdownlint rules and standalone runner (#1486) _(affects: crates: ox_content_cli, ox_content_markdown_lint, ox_content_napi; npm: @ox-content/napi, @ox-content/vite-plugin; ci, docs, tooling, workspace metadata)_
- strengthen Markdown checks with opt-in prose rules and parallel execution (#1480) _(affects: crates: ox_content_cli, ox_content_lsp, ox_content_markdown_lint, ox_content_napi, ox_content_parser; npm: @ox-content/napi, @ox-content/vite-plugin, vscode-ox-content; ci, docs, tooling, workspace metadata)_
- validate glob-specific schemas in builds and editors (#1472) _(affects: npm: @ox-content/vite-plugin, vscode-ox-content; docs, tooling, workspace metadata)_
- add a modern interactive Markdown reader (#1471) _(affects: npm: @ox-content/vite-plugin; docs, tooling, workspace metadata)_
- add guided project and IDE setup (#1470) _(affects: npm: @ox-content/cli, @ox-content/vite-plugin; ci, docs, editor extensions, tooling, workspace metadata)_
- add fast native Markdown lint (#1468) _(affects: crates: ox_content_lsp, ox_content_mermaid; npm: @ox-content/vite-plugin; docs, tooling, workspace metadata)_

### Bug Fixes

- prepare Zed registration for maintainer submission (#1505) _(affects: npm: vscode-ox-content; ci, docs)_
- replace unmaintained YAML parser with serde_norway (#1506) _(affects: workspace metadata)_
- bootstrap npm OIDC without a public release (#1500) _(affects: ci, docs, tooling)_
- publish Open VSX extensions with OIDC (#1499) _(affects: ci, docs, tooling)_
- publish the authoring package as @ox-content/cli (#1498) _(affects: npm: @ox-content/cli; ci, docs)_
- end the circle reveal on the new theme and carry named elements (#1495) _(affects: crates: ox_content_ssg; npm: @ox-content/vite-plugin; docs)_
- restore the sidebar before first paint and respect page layout options (#1493) _(affects: crates: ox_content_ssg; npm: @ox-content/vite-plugin; docs)_
- prevent configuration reload and timer races _(affects: npm: @ox-content/vite-plugin)_
- resolve npm advisories blocking authoring CI _(affects: workspace metadata)_
- eliminate fence false positives and prefer longest terms (#1481) _(affects: crates: ox_content_markdown_lint; docs)_
- keep transformed values inside the validation worker (#1478) _(affects: npm: @ox-content/vite-plugin)_
- preserve LF patch files on Windows checkouts (#1476)
- repair first-package npm bootstrap and add preparation mode (#1474) _(affects: docs, tooling)_
- keep navigation transition opt-in inline (#1462) _(affects: crates: ox_content_ssg; npm: @ox-content/vite-plugin)_

### Performance

- reuse buffers and stream native diagnostic output (#1482) _(affects: crates: ox_content_cli, ox_content_markdown_lint; ci, docs, tooling)_

### Refactoring

- move authoring commands to Rust (#1479) _(affects: crates: ox_content_cli, ox_content_napi; npm: @ox-content/napi, @ox-content/vite-plugin; ci, docs, tooling, workspace metadata)_

## [3.2.14] - 2026-10-09

### Features

- release patches from vX.Y.x maintenance lines (#1494) _(affects: ci, docs, tooling)_

### Bug Fixes

- end the circle reveal on the new theme and carry named elements (#1495) _(affects: crates: ox_content_ssg; npm: @ox-content/vite-plugin; docs)_
- restore the sidebar before first paint and respect page layout options (#1493) _(affects: crates: ox_content_ssg; npm: @ox-content/vite-plugin; docs)_

## [3.2.13] - 2026-09-29

### Features

- keep repeated JSDoc tags and every extracted field in plugin docs (#1458) _(affects: crates: ox_content_docs, ox_content_napi, ox_content_profile_cli; npm: @ox-content/napi, @ox-content/vite-plugin; docs, tooling)_

## [3.2.12] - 2026-09-29

### Bug Fixes

- stop linking declared names in type annotations and keep type literal separators (#1454) _(affects: crates: ox_content_docs)_
- update fast-uri security override (#1455) _(affects: workspace metadata)_

## [3.2.11] - 2026-09-26

### Features

- support Flow-typed sources (#1448) _(affects: crates: ox_content_docs; docs)_

## [3.2.10] - 2026-09-25

### Performance

- reduce short-text processing overhead (#1445) _(affects: crates: ox_content_parser, ox_content_renderer; ci, docs, tooling)_
- improve native parse and render throughput (#1444) _(affects: crates: ox_content_allocator, ox_content_parser, ox_content_renderer; ci, tooling)_

## [3.2.9] - 2026-09-24

### Features

- validate releases through maintainer pull requests (#1436) _(affects: crates: ox_content_parser, ox_content_renderer; ci, docs, tooling)_

### Bug Fixes

- stop double-escaping code spans inside steps (#1441) _(affects: crates: ox_content_transform)_
- retry transient preview service connections (#1439) _(affects: ci)_
- publish nightly previews with Vite-managed pnpm (#1438) _(affects: ci)_
- repair tool paths, nightly Rust lanes, and a racy replan test (#1435) _(affects: npm: @ox-content/vite-plugin; ci, tooling)_

### Documentation

- describe pull request releases and immutable tags (#1437) _(affects: docs)_

## [3.2.8] - 2026-09-17

### Features

- improve MDC hover and definition _(affects: crates: ox_content_lsp; docs, workspace metadata)_

## [3.2.7] - 2026-09-17

### Features

- allow hiding header logo _(affects: crates: ox_content_napi, ox_content_ssg; npm: @ox-content/napi, @ox-content/vite-plugin; docs)_

## [3.2.6] - 2026-09-15

### Features

- sync document colours _(affects: npm: @ox-content/vite-plugin; docs)_

## [3.2.5] - 2026-09-15

### Bug Fixes

- preserve dev Svelte scoped CSS _(affects: npm: @ox-content/vite-plugin)_

## [3.2.4] - 2026-09-14

### Bug Fixes

- preserve frontmatter key order _(affects: crates: ox_content_napi, ox_content_transform; npm: @ox-content/napi; workspace metadata)_

## [3.2.3] - 2026-09-13

### Features

- add frontmatter document helpers _(affects: crates: ox_content_napi, ox_content_transform; npm: @ox-content/napi; docs)_

## [3.2.2] - 2026-09-12

### Features

- add collection validation command _(affects: npm: @ox-content/vite-plugin; docs)_

## [3.2.1] - 2026-09-12

### Bug Fixes

- keep html host runtime package-owned _(affects: npm: @ox-content/vite-plugin, @ox-content/vite-plugin-svelte; docs)_

## [3.2.0] - 2026-09-11

### Features

- validate frontmatter during manifest builds _(affects: npm: @ox-content/vite-plugin; ci, docs)_

## [3.1.8] - 2026-09-11

### Bug Fixes

- resolve inherited tsconfig stylesheet imports _(affects: npm: @ox-content/vite-plugin, @ox-content/vite-plugin-svelte; workspace metadata)_

## [3.1.7] - 2026-09-10

### Bug Fixes

- resolve dev SSR stylesheet aliases (#1407) _(affects: npm: @ox-content/vite-plugin, @ox-content/vite-plugin-svelte)_

## [3.1.6] - 2026-09-10

### Bug Fixes

- retain Svelte SSR stylesheet roots _(affects: npm: @ox-content/vite-plugin, @ox-content/vite-plugin-svelte)_

## [3.1.5] - 2026-09-10

### Features

- orchestrate island head assets _(affects: npm: @ox-content/islands, @ox-content/vite-plugin, @ox-content/vite-plugin-solid, @ox-content/vite-plugin-svelte; docs, tooling)_

## [3.1.4] - 2026-09-09

### Features

- expose shared html host contract _(affects: npm: @ox-content/islands, @ox-content/vite-plugin, @ox-content/vite-plugin-solid, @ox-content/vite-plugin-svelte; docs, tooling)_

### Bug Fixes

- dispatch Mermaid fences to the native renderer (#1398) _(affects: npm: @ox-content/vite-plugin)_
- ignore project config for standalone snippet checks (#1397) _(affects: npm: @ox-content/vite-plugin)_

### Performance

- render repeated diagram sources once per document (#1396) _(affects: crates: ox_content_mermaid)_
- prepare abbreviation candidates once (#1388) _(affects: crates: ox_content_transform)_
- share repeated SpeakerDeck metadata requests (#1392) _(affects: npm: @ox-content/vite-plugin; tooling)_
- reuse asynchronous native module normalization (#1395) _(affects: npm: @ox-content/vite-plugin)_
- reuse repeated KaTeX rendering within documents (#1391) _(affects: npm: @ox-content/vite-plugin; tooling)_
- skip inactive extension passes (#1390) _(affects: crates: ox_content_transform)_
- scan BudouX protected blocks without copying HTML (#1386) _(affects: npm: @ox-content/vite-plugin; tooling)_
- protect static diagrams in one pass (#1385) _(affects: npm: @ox-content/vite-plugin; tooling)_

## [3.1.3] - 2026-09-09

### Features

- support custom host adapters (#1383) _(affects: npm: @ox-content/vite-plugin, @ox-content/vite-plugin-svelte; docs, tooling, workspace metadata)_

### Bug Fixes

- serve published assets during failed replans (#1380) _(affects: npm: @ox-content/vite-plugin)_

### Performance

- validate URL schemes without heap allocation (#1382) _(affects: crates: ox_content_renderer)_
- skip long table cell runs with memchr (#1381) _(affects: crates: ox_content_parser)_
- reserve table cells to the exact column count (#1379) _(affects: crates: ox_content_parser)_
- stream heading attributes from reusable buffers (#1378) _(affects: crates: ox_content_renderer)_

## [3.1.2] - 2026-09-09

## [3.1.2-beta.0] - 2026-09-09

### Bug Fixes

- skip embeds during html host island discovery _(affects: npm: @ox-content/vite-plugin-solid)_
- publish stable MPA navigation CSS (#1369) _(affects: crates: ox_content_ssg; npm: @ox-content/vite-plugin; docs)_

### Performance

- cache repeated HTML minifier callbacks _(affects: npm: @ox-content/vite-plugin)_

## [3.1.1] - 2026-09-08

## [3.1.1-beta.1] - 2026-09-08

### Bug Fixes

- include imported SSR chunk CSS _(affects: npm: @ox-content/vite-plugin)_

## [3.1.1-beta.0] - 2026-09-08

### Bug Fixes

- repair SSR stylesheet and route invalidation _(affects: npm: @ox-content/vite-plugin)_
- preserve table escaped pipe spans _(affects: crates: ox_content_parser)_
- run hooks in footnote definitions _(affects: crates: ox_content_renderer)_

## [3.1.0] - 2026-09-07

### Features

- add opt-in wiki links _(affects: crates: ox_content_mdast, ox_content_napi, ox_content_parser, ox_content_renderer, ox_content_wasm; npm: @ox-content/napi, @ox-content/unplugin)_
- add heading attributes option _(affects: crates: ox_content_ast, ox_content_mdast, ox_content_napi, ox_content_parser, ox_content_renderer, ox_content_search, ox_content_transform, ox_content_wasm; npm: @ox-content/napi, @ox-content/unplugin, @ox-content/vite-plugin)_

### Bug Fixes

- canonicalize deleted watch paths _(affects: npm: @ox-content/vite-plugin)_
- pipeline SSR styles through Vite _(affects: npm: @ox-content/vite-plugin)_
- normalize CRLF line endings _(affects: crates: ox_content_mdast, ox_content_parser, ox_content_renderer)_
- repair root declaration imports _(affects: npm: @ox-content/vite-plugin; tooling)_
- annotate changelog impact scopes _(affects: tooling)_

## [3.0.0] - 2026-09-07

### Features

- discover SSR stylesheet roots (#1344)
- discover html host islands from collections (#1343)
- add configured markdown renderer (#1342)
- serve feed outputs in dev (#1341)
- plan collection assets from documents (#1340)
- share collection asset manifest context (#1339)
- expose stylesheet artifact content (#1338)
- add custom host renderer factory (#1337)

### Bug Fixes

- publish virtual collections declarations (#1336)
- recognize CR line endings (#1334)
- publish custom host output context types (#1335)
- remap footnote definition child spans (#1333)
- parse digit-prefixed inline math (#1332)
- curl elision apostrophes as closing quotes (#1331)

## [3.0.0-beta.17] - 2026-09-06

### Features

- add output data and html minification

### Bug Fixes

- preserve profile avatar shapes

## [3.0.0-beta.16] - 2026-09-06

### Bug Fixes

- handle beta autolink and watcher regressions (#1310)

## [3.0.0-beta.15] - 2026-09-05

### Features

- own dev assets and dependencies
- add slot-preserving html host renderer
- support multi-source git lastmod

### Bug Fixes

- harden dev dependency cache
- resolve css-only stylesheet assets

## [3.0.0-beta.14] - 2026-09-05

### Features

- add native extension controls

## [3.0.0-beta.13] - 2026-09-05

### Features

- resolve island stylesheets via assets context
- generate selected Solid island registry

## [3.0.0-beta.12] - 2026-09-05

### Bug Fixes

- preserve public declaration export names

## [3.0.0-beta.11] - 2026-09-05

### Features

- own lifecycle and document assets

## [3.0.0-beta.10] - 2026-09-05

### Bug Fixes

- add browser-safe HTML host client (#1282)

## [3.0.0-beta.9] - 2026-09-05

### Features

- expose output contracts

## [3.0.0-beta.8] - 2026-09-03

### Features

- support collection asset aliases

### Bug Fixes

- update fast-uri security override

## [3.0.0-beta.7] - 2026-09-02

### Bug Fixes

- preserve currentColor for animated masks
- keep block embeds out of their paragraph, and quiet the card header (#1267)

## [3.0.0-beta.6] - 2026-09-02

### Bug Fixes

- quiet the component chrome (#1265)
- preserve entity ranges after decoding HTML entities (#1266)

## [3.0.0-beta.5] - 2026-09-01

### Bug Fixes

- avoid broken favicon candidates
- decode syndication text entities
- avoid colon syntax source scan matches

### Documentation

- prefer vp package-manager tabs

## [3.0.0-beta.4] - 2026-09-01

### Bug Fixes

- polish preset chrome and code spacing
- preserve VitePress object social icons

### Documentation

- add Rust and Go playground samples

## [3.0.0-beta.3] - 2026-09-01

### Features

- add oxct toolchain and typed theme generators (#1249)

### Bug Fixes

- run oxct lsp from bundled native binding (#1251)
- correct moved benchmark workspace links
- run PR benchmarks from legacy checkout roots (#1247)

## [3.0.0-beta.2] - 2026-09-01

### Features

- support Solid 2 native compiler (#1245)
- expose self-hosted asset contract (#1240)

### Bug Fixes

- repair the editor extension publish under pnpm 12 (#1237)

### Performance

- bound concurrent page transforms (#1243)

### Documentation

- fix ja/index.md link (#1242)

## [3.0.0-beta.1] - 2026-08-31

### Bug Fixes

- repair the docs deploy and nightly preview under pnpm 12 (#1229)
- stop an unpaired `][` hanging the linter forever (#1223)
- stop a non-ASCII line after a list aborting (#1220)
- stop a second attribute block dropping text and aborting (#1219)
- decode attribute values once instead of escaping them twice (#1215)
- stop truncating unquoted attribute values at the first slash (#1214)
- stop nested brackets costing exponential time (#1210)
- bound every nesting path, not just block quotes (#1211)

### Performance

- stop six scans costing quadratic time on ordinary text (#1234)
- stop MDX braces costing quadratic time (#1228)
- resolve git lastmod in one walk instead of one per page (#1231)
- render across browsers instead of pages in one browser (#1232)
- stop a run of unclosed brackets costing quadratic time (#1227)
- stop a long line costing quadratic time (#1225)
- resume the stable-prefix scan instead of rescanning (#1218)
- batch SSG rendering and skip empty embeds (#1208)
- resolve the pager by walking the sidebar, not copying it (#1217)
- find a free footnote slug without scanning every footnote (#1216)
- stop rescanning to the blank line per reference definition (#1212)
- make emphasis pairing linear in delimiter count (#1213)

### Documentation

- refresh mizchi runtime tables

## [3.0.0-beta.0] - 2026-08-29

## [3.0.0-alpha.18] - 2026-08-29

### Features

- hydrate islands inside MDX document-props templates (#1199)
- expose a reusable circular theme-change transition (#1198)
- add Nu, Fish, CMake, and Vimscript grammars (#1186)
- expose copy sizing tokens (#1180)
- add copy link client initializer (#1178)

### Bug Fixes

- stop the whole page sinking dark during navigation (#1197)
- give the docs a real mobile type scale and rhythm (#1193)
- stop the page flashing during cross-document navigation (#1191)
- preserve Nix-specific captures (#1185)
- match sveltweet action contract (#1179)
- preserve reader-chrome subpath declarations (#1176)
- align replies placement with sveltweet (#1173)
- harden alpha recovery workflow (#1171)
- add alpha publish recovery workflow (#1170)

### Performance

- avoid duplicate theme gallery build (#1181)

### Documentation

- spell the YouTube tag like every other embed (#1200)
- name every package-registry metric (#1194)
- give every provider card a real preview (#1192)

## [3.0.0-alpha.17] - 2026-08-28

### Features

- expose custom host copy controls (#1168)
- add Shiki migration variants (#1166)

### Bug Fixes

- match full-card action geometry (#1169)

## [3.0.0-alpha.16] - 2026-08-28

### Features

- add Dragon dark variant (#1163)

### Bug Fixes

- isolate cards from prose image rules (#1162)

## [3.0.0-alpha.15] - 2026-08-28

### Bug Fixes

- isolate full cards from host prose styles (#1159)

### Performance

- emit KaTeX assets only for sites that render math (#1158)

## [3.0.0-alpha.14] - 2026-08-28

### Features

- stop shipping KaTeX parse failures into the page (#1156)
- prefix config asset paths with base (#1154)
- build edit links for GitLab, Bitbucket, and Gitea (#1152)
- expose token CSS rendering for bare and custom hosts (#1131)

### Bug Fixes

- run the transformers hook (#1153)
- keep the build machine's path out of edit links (#1151)
- step the pager over sidebar group headers (#1150)
- end bare URLs at CJK sentence punctuation (#1148)
- stop the 404 page from marking every sidebar group active (#1149)
- keep the [[toc]] directive working (#1155)
- read page titles through heading markup (#1147)
- repair card presentation defects (#1134)
- stop reading Markdown link labels as citations (#1135)
- match the table focus ring to the scrollable marker (#1130)
- polish component previews (#1123)

## [3.0.0-alpha.13] - 2026-08-27

### Features

- expose browser-only table entrypoint (#1121)
- build the workspace binaries with crane (#1117)

### Bug Fixes

- add CommonJS declaration condition (#1122)

### Refactoring

- move the flake to flake-parts and split it into tools/nix/ modules (#1116)

## [3.0.0-alpha.12] - 2026-08-27

### Features

- add asciinema, Loom, Figma, note.com, Google Slides, and Replit (#1113)

### Bug Fixes

- refresh the flake inputs and pin Rust from rust-toolchain.toml (#1115)

## [3.0.0-alpha.11] - 2026-08-27

### Features

- distinguish the fetch-side embed failure modes (#1112)
- expose redirect planning through NAPI (#1105)
- persist provider card metadata across builds (#1102)
- add CodeSandbox playground cards (#1098)
- bring native feed generation to parity with the TypeScript writer (#1092)
- report native artifact size on migration PRs (#1093)
- add PowerShell, Zig, Haskell, Elixir, Scala, and R grammars (#1067)
- add Less, XML, Lua, HCL, Make, and diff grammars (#1060)
- expose pure feed file rendering (#1059)
- add build-time BudouX segmentation (#1057)
- add bibliography-backed citations (#1053)
- add labeled cross references (#1051)
- add Graphviz DOT rendering (#1049)
- add Vimeo and Twitch cards (#1048)
- add playground provider cards (#1047)
- add GitHub resource cards (#1046)
- add package registry cards (#1045)
- accept programmatic item sources (#1044)
- add provider cards (#1025)
- support host-only output (#1041)
- add conditional content blocks (#1027)
- add project sandbox payloads (#1026)
- polish advanced authoring affordances (#1023)

### Bug Fixes

- register the redirect bindings across the wrapper surface (#1109)
- ship provider card CSS on pages built only from provider cards (#1096)
- stop double-spacing lines in titled code blocks (#1089)
- drop loading states no embed can reach (#1097)
- degrade an unresolvable embed to a link instead of leaking its tag (#1082)
- repair the live embed examples on the embeds page (#1086)
- theme the embed error colour and scale slide decks (#1091)
- stop highlighting mdx fences as JavaScript (#1085)
- highlight the commands inside package-manager tabs (#1088)
- parse feed dates through the native parser (#1068)
- honour reduced-motion in embed and island styles (#1065)
- name the Spotify embed frame (#1064)
- untrack generated API reference markdown (#1062)
- repair Open Graph card metadata and drop the favicon beacon (#1061)
- make markdown tables keyboard-scrollable (#1058)
- hydrate server-rendered islands (#1056)
- harden social component theme resets (#1040)
- apply route prefix to item URLs (#1043)
- skip output writes on dev server close (#1042)

### Performance

- stop paying for work the cache already did (#1076)

### Refactoring

- move the pass into Rust (#1111)
- render crawl manifests through the native generator (#1104)
- render feed bodies through the native generator (#1103)
- drive media embeds from a provider registry (#1066)
- resolve YouTube video ids through native transform (#1063)
- resolve page routes through native ssg (#1028)
- parse markdown source frontmatter natively (#1029)

### Documentation

- point Spotify and Apple Music examples at real releases (#1087)
- audit TypeScript modules for Rust migration (#1078)

## [3.0.0-alpha.10] - 2026-08-26

### Features

- add static timeline blocks (#1024)
- add component matrix (#1019)
- add static image galleries (#1022)
- add Reddit cards (#1021)
- run Rust Go and Python examples (#1020)
- generate OpenAPI reference docs (#1018)
- add rich query model and result cards (#1017)
- audit generated-site metadata conflicts (#1015)
- polish GA authoring and runtime states (#1014)
- accept Svelte document props (#1016)
- add Speaker Deck cards (#1013)
- add opt-in parameterized Markdown partials (#1012)
- add native audio and video players (#1009)
- add abbreviation and glossary term expansion (#898) (#1011)
- render opt-in definition lists (#1008)
- raise default theme and package quality (#858) (#1006)
- generate tables from CSV and JSON sources (#1001)
- expose output features to custom hosts (#878) (#1003)
- add an opt-in NotByAI authorship badge (#1000)
- harden checker and language-server diagnostics (#1004)
- add an opt-in Apple Music iframe embed (#998)
- add inline keyboard key notation (#942) (#1002)
- generate self-hosted Iconify CSS for used icons (#933) (#1005)
- add code-group fence syntax (#999)
- add copy-as-markdown on documentation pages (#975) (#994)
- support named feeds and channel metadata (#992)
- expand native grammar coverage for common languages (#990)
- fetch and self-host configured web fonts (#997)
- expose built-in component CSS to module-transformer consumers (#995)
- support mounting a content root under a route prefix (#931) (#991)
- add provider selection and CI auto-detection (#926) (#988)
- render Markdown from OxContentOptions (#877) (#986)
- enrich tweet cards (#970)
- render rich static cards (#965)
- preview color presets (#950)
- add satori renderer mode (#949)
- add adjacent language aliases (#943)

### Bug Fixes

- use redirects.provider in the routePrefix test (#996)
- continue eliminating panic-prone production paths (#853) (#993)
- reserve built-in components before MDX island lowering (#879) (#989)
- match react-tweet full-card actions and timezone (#922) (#987)
- keep core SSG plugins in oxContentSvelte (#927) (#985)
- skip HTML pages for host wildcard rules (#929) (#984)
- preserve remote executor endpoints (#982)
- preserve inline media attributes (#972)
- normalize block embed paragraphs (#971)
- contain mobile menu scrolling (#969)
- preserve indented JSX children (#964)
- add full-card copy affordance (#957)
- quiet copy button chrome (#955)
- refine mobile header nav (#953)
- keep native preview external (#952)
- separate steps preview from source (#939)
- highlight tab markup examples as html (#938)
- polish tabs and install examples (#934)
- render StackBlitz iframes (#923)
- tune magic link chips (#921)

### Performance

- lazy-load optional docs widgets by feature (#872) (#1010)
- audit build, artifact, runtime, and rendered-output budgets (#1007)
- avoid duplicate branch preview builds (#981)
- skip benchmark helper previews (#980)
- skip preview helper benchmarks (#979)
- skip neutral preview releases (#978)
- skip test-only benchmark runs (#977)
- skip unchanged api doc writes (#967)
- skip unchanged theme gallery writes (#966)
- remove ineffective plugin imports (#959)
- target PR benchmark lanes (#928)

### Documentation

- mark embed examples as mdx (#961)

## [3.0.0-alpha.9] - 2026-08-25

### Features

- add typo-tolerant local matching (#868)

### Bug Fixes

- return Code Play TypeScript fallback diagnostics when tsgo is unavailable (#916)
- preserve Code Play remote endpoints for hydrated Python runs (#916)
- preserve attrs on inline links and transformed images (#935)
- expand MDX parser and renderer edge-case coverage (#894)
- snapshot framework MDX island outputs (#852)
- soften code copy button (#920)
- avoid empty table stretch columns (#919)
- keep block embeds out of generated paragraphs (#936)
- restore typed hover overlays (#918)
- contain mobile menu scrolling (#915)
- highlight WebContainer examples as MDX (#914)
- keep browser cancellation responsive (#870)

### Performance

- avoid duplicate branch preview builds on pull requests (#851)
- skip package preview releases for benchmark-helper edits (#851)
- skip PR benchmarks for package-preview helper edits (#851)
- skip package preview releases for neutral PR edits (#851)
- skip PR benchmarks for test-only package edits (#851)

## [3.0.0-alpha.8] - 2026-08-25

### Bug Fixes

- skip prerelease marketplace publish (#865)

## [3.0.0-alpha.7] - 2026-08-25

### Performance

- report build and rendered output benchmarks (#862)

## [3.0.0-alpha.6] - 2026-08-25

### Features

- render semantic ordered footnotes (#824) (#850)
- add configurable rich magic links (#825) (#848)
- publish Markdown source companion files (#826) (#849)
- add visible heading permalinks (#829) (#847)
- aggregate external feeds into the blog index (#827) (#846)
- persist Open Graph metadata across builds (#823) (#844)
- include Git lastmod timestamps in sitemap.xml (#843)
- honor YouTube start times (#822) (#842)
- filter the dialog by language and version (#838)
- add a full-fidelity static card with sveltweet visual parity (#833) (#839)
- render quoted posts and reply metadata (#835)
- render video and animated GIF media (#832) (#836)

### Bug Fixes

- hide SIMD nibble tables on non-vector targets (#830)

### Performance

- deduplicate identical page resources by content (#828) (#845)

### Documentation

- add react-tweet and sveltweet license notices (#840) (#841)

## [3.0.0-alpha.5] - 2026-08-25

### Features

- add build-time page-head API and built-in SEO (#821)
- deduplicate identical page resources by content (#828)

## [3.0.0-alpha.4] - 2026-08-25

### Features

- add native TOML and WGSL grammars (#817)

### Bug Fixes

- keep tsgo external and find payloads after wrap (#815)
- typeset multiline display math blocks (#816)
- keep successful Rust runs on the stdio tab (#813)
- keep Code Play Run clear of the copy control (#814)
- decode numeric HTML entities in play fences (#812)

### Refactoring

- drop leftover shiki names from highlight markup (#818)

## [3.0.0-alpha.3] - 2026-08-25

### Bug Fixes

- make vpr release alpha work under Node (#811)
- handle optional and rest tuple types (#810)

## [3.0.0-alpha.2] - 2026-08-25

### Features

- add file-tree icons and polish GitHub, tabs, and cards (#806)
- typeset $…$ / $$…$$ with optional KaTeX (#805)
- resolve per-document component imports for islands (#789) (#804)
- add opt-in git contributors (#797)
- add opt-in blog index authors tags and archive (#791)
- export AST metadata from Vite modules (#795)
- generate opt-in section index pages (#790)
- add opt-in page resources and image processing (#798)
- emit opt-in JSON-LD structured data (#794)
- add opt-in typed hover overlays for TypeScript fences (#792)
- add opt-in PWA manifest and service worker (#793)
- drive framework islands from the MDX AST (#660) (#801)

### Bug Fixes

- first slice of input-triggered panic hardening (#799)
- keep @types/vscode aligned with engines.vscode

### Documentation

- mark shipped 3.0 built-ins and align theme peers (#803)
- match Japanese guides to English depth (#800)
- add built-in MDX example and clarify defaults (#796)

## [3.0.0-alpha.1] - 2026-08-25

### Upgrade Notes

- First 3.0 alpha. npm packages publish to the `alpha` dist-tag; `latest` stays on 2.90.0. Install with `@ox-content/vite-plugin@alpha`.
- Shiki is gone. `highlightTheme` and `highlightLangs` are removed. `highlight: true` uses tree-sitter only; languages without a grammar stay plain.
- Built-ins, MDX, versioning, and Code Play stay opt-in.
- `@ox-content/code-play` is published for the first time.
- APIs may still change before 3.0.0.

### Features

- enable MDX for .mdx source files (#788)
- expose MDX through bindings and mdast (#787)
- localize sidebar navigation labels (#784)
- add opt-in docs versioning, v2.90 snapshot, and Japanese guides (#754)
- add opt-in taxonomies and related pages (#753)
- add opt-in hosted search provider adapter (#752)
- add opt-in header nav, announcement bar, and page chrome (#750)
- add opt-in team members page (#749)
- add opt-in skip link and print styles (#748)
- add opt-in locale switcher (#746)
- add opt-in breadcrumbs (#747)
- render markdown children inside JSX islands (#745)
- add opt-in RSS, Atom, and JSON feeds (#734)
- add opt-in custom 404 page (#733)
- add opt-in redirects, aliases, and path rewrites (#732)
- add opt-in permalinks and frontmatter cascade (#743)
- add opt-in file tree blocks (#724)
- serialize XSS-safe island props from JSX attributes (#744)
- add opt-in `$` / `$$` math (#717)
- add opt-in draft, unlisted, and scheduled pages (#739)
- add opt-in card and link-card blocks (#726)
- parse document-level flow and text expressions (#741)
- parse JSX fragments, spreads, and member names (#736)
- add opt-in step lists (#727)
- parse import and export as MdxjsEsm (#729)
- add opt-in copy, external-link, and back-to-top chrome (#725)
- add opt-in figures and lazy images (#720)
- add opt-in sitemap, robots.txt, and llms.txt (#723)
- parse JSX elements when mdx is enabled (#722)
- add opt-in inline badges (#719)
- add opt-in Markdown file includes (#718)
- make the right-hand page outline opt-in (#715)
- add opt-in ::: tip custom containers (#707)
- add opt-in previous/next page links (#713)
- add AST nodes and parser option (#686)
- hide dead SSG Typecheck and expose Cancel (#712)
- drop Shiki and highlight with tree-sitter only (#710)
- prove SSG hydrate+Run in CI and add session.cancel() (#648) (#711)
- run browser JavaScript in a sandboxed iframe (#705)
- emit a self-contained auto-hydrating browser client (#703)
- harden playground proxies and document endpoints (#663)
- dedicated stderr viewer and stdout/stderr API (#662)
- add opt-in plugin for on-demand sample execution (#649)

### Bug Fixes

- preserve documentation version in sidebar navigation (#785)
- stabilize MPA navigation (#783)
- enforce generated link integrity (#782)
- keep default surfaces flat (#781)
- make code copy an interaction icon (#780)
- compact mobile breadcrumb spacing (#779)
- harden mobile menu interactions (#777)
- restore mobile content gutters (#776)
- eliminate doubled table borders (#773)
- keep copy control clear of code (#772)
- align nested sidebar hierarchy (#771)
- keep locale nav current and theme header selects (#758)
- split header-chrome tests under the file line limit (#757)
- skip landing-page chrome and honor announcement dismiss (#756)
- regenerate stale API reference pages (#755)
- split locale-switcher Vite tests under the file line limit (#751)
- keep generated declarations in NAPI sort order (#728)
- keep steps preamble and refresh NAPI declarations (#737)
- keep CI NAPI JSDoc newline encoding in API examples (#721)
- build Code Play before Void docs deploy (#716)

### Performance

- skip GFM autolink rewrite when a block has no bare URL (#643)
- gate default autolinks with a reused :// finder (#642)
- scan pre-pass newlines with 32-byte NEON (#641)

### Documentation

- fold remaining security notes onto main (#648) (#704)
- add Ox Content 3.0 and docs-site feature roadmaps (#708)
- expand the guide and add a standalone example (#697)

## [2.90.0] - 2026-08-23

### Features

- highlight markdown, block and inline (#619)
- expose the tree-sitter highlighter to JavaScript (#615)
- cover python, go, java, c, c++ and yaml (#614)
- add a tree-sitter syntax highlighter (#613)

### Bug Fixes

- sort JSDoc tag keys so checked-in docs.json is stable (#640)
- keep type cross-reference links after highlighting (#638)
- emit HTML attribute names, not React prop names (#637)
- serve every page that asks for the bindings at once (#632)
- stop truncating generated examples at their first blank line (#626)

### Performance

- intern paragraph-sized nodes so Text cells pack at 32 bytes (#636)
- scan inline markers 32 bytes at a time with overlapping tails (#635)
- reserve the document block list from source density (#634)
- intern large AST nodes so the common cells pack densely (#633)
- highlight a page off the main thread (#631)
- spread a page's distinct snippets across threads (#630)
- load only the grammars a page's pending blocks name (#628)
- highlight one exotic block without surrendering the page (#625)
- highlight a repeated snippet once per page (#624)
- read through the links inside a member type (#623)
- highlight a page's code without an HTML round trip (#620)
- render plain-text blocks natively (#617)
- highlight natively where a grammar exists (#616)

### Documentation

- regenerate the checked-in API reference and fail CI on drift (#639)
- record the MSRV bump in the v2.89.0 notes

## [2.89.0] - 2026-08-22

### Upgrade Notes

- **The Rust crates now require Rust 1.95.0 and build on edition 2024** (#607).
  The previously declared MSRV of 1.83.0 had not been buildable for some time —
  `oxc_parser`, `oxc_allocator` and `oxc_ast` all require 1.95.0 — so this
  corrects the declaration rather than raising the real requirement. The npm
  packages are unaffected.

### Features

- complete bare mode and let ssg.render take a theme component (#612)

### Bug Fixes

- stop inlining package imports into .ts templates (#611)

### Performance

- copy short escape runs without memmove (#610)
- stop walking the arena AST to drop it (#606)

## [2.88.0] - 2026-08-22

### Bug Fixes

- generate OG images in bare mode (#605)
- export the ./jsx-runtime subpath (#604)
- stop rewriting other origins' .md URLs (#603)

### Performance

- reuse first list dispatch result (#599)
- reject impossible prepass candidates (#597)
- reuse parsed list siblings (#596)
- fast-path plain inline text (#595)
- eliminate default-path allocations (#593)

## [2.87.0] - 2026-08-21

### Features

- composable theme presets — 27 skins × 45 colour schemes (#589)

### Bug Fixes

- make build:npm reach the nested theme packages (#590)
- satisfy the two lints Rust 1.98 turned on (#591)

### Documentation

- generate the gallery at build time, and show every preset (#592)

## [2.86.0] - 2026-08-18

### Performance

- classify escape bytes with a SIMD nibble lookup (-8% render) (#588)
- classify inline markers with a SIMD nibble lookup (-9% parse) (#587)
- gate URL autolinking on `://` instead of `:` (-7% render) (#586)
- stop re-probing for a table on every table row (-13% on the span) (#585)
- fuse the code-span newline probe into the closer scan (-3% parse) (#584)
- skip fenced-code interiors in the pre-pass (-3% parse) (#583)
- cover the escape tail with an overlapping word read (-4% render) (#582)
- let the table probe hand back the line end (-2% parse) (#581)
- reject autolink candidates on `://` instead of `:` (-4% parse) (#579)
- reserve inline children from the content length (-4% parse) (#577)
- scan pre-pass lines with SWAR instead of memchr (-10% on the pass) (#576)

### Refactoring

- move the inline reserve heuristic beside push_text (#578)

## [2.85.0] - 2026-08-18

### Performance

- gate URL autolinking on `://` instead of `:` (-7% render) (#586)
- stop re-probing for a table on every table row (-13% on the span) (#585)
- fuse the code-span newline probe into the closer scan (-3% parse) (#584)
- skip fenced-code interiors in the pre-pass (-3% parse) (#583)
- cover the escape tail with an overlapping word read (-4% render) (#582)
- let the table probe hand back the line end (-2% parse) (#581)
- reject autolink candidates on `://` instead of `:` (-4% parse) (#579)
- reserve inline children from the content length (-4% parse) (#577)
- scan pre-pass lines with SWAR instead of memchr (-10% on the pass) (#576)

### Refactoring

- move the inline reserve heuristic beside push_text (#578)

## [2.84.0] - 2026-08-17

### Performance

- walk short inline runs before the chunked scan (+8-16% on the routine) (#575)
- scan for escapes with SWAR word tests (+40-67% on the routine) (#573)
- key the heading-id map by CompactString (-43% allocations) (#572)

### Documentation

- refresh the benchmark tables and the ratios quoted around them (#574)

## [2.83.0] - 2026-08-17

### Features

- add detail-tier micro-spans with guard-cost calibration (#562)

### Bug Fixes

- stop the gfm option from disabling its own sub-features (#567)

### Performance

- reuse arena and renderer per call, return plain objects (#570)
- gate the URL-autolink scan on a required byte (-23% render on prose) (#568)
- re-enable wasm-opt with the post-MVP feature set (-7% module size) (#566)
- fold soft line breaks into the running text node (#565)
- gate and deduplicate the GFM autolink post-pass (#563)
- win back the md4x benchmark on small documents (#560)

## [2.82.1] - 2026-08-13

### Bug Fixes

- publish compatible Vite peer ranges

## [2.82.0] - 2026-08-13

### Features

- make cjkEmphasis pair runs against CJK punctuation (#545) (#548)
- add SolidJS integration (#540) (#546)
- add boundary-free ox-content rows to the native competitor runner (#524)

### Performance

- chunk-scan JSON string escaping and drop per-number allocations (#522)

### Documentation

- measure and publish CommonMark conformance per engine (#545) (#547)
- publish TypeScript renderer results (#539)
- expand built-in features into per-feature guides with live examples (#527)
- refresh benchmark numbers (#526)
- retire the "cargo doc for JavaScript" tagline (#525)

## [2.81.0] - 2026-07-18

### Features

- add native competitor rows (pulldown-cmark, Grok Build markdown) (#513)
- span the parser pre-passes and inline post-passes (#511)

### Performance

- reject autolink candidates on the second byte before prefix checks (#520)
- pre-size the arena from the source length (#519)
- skip the pre-pass line scan when the source has no "]:" (#517)
- close HTML blocks with whole-block searches instead of per-line scans (#515)
- fuse the reference and footnote pre-passes behind first-byte dispatch (#512)

### Refactoring

- split native-competitors main.rs under file line limit (#514)

## [2.80.0] - 2026-07-18

### Features

- implement GFM footnotes (#507)
- implement the GFM tagfilter extension (#506)
- GFM autolink extension and extension spec suite (#505)
- complete HTML block start conditions (#500)
- lazy continuation for block quotes (#499)
- support link reference definitions (#494)
- decode entity and numeric character references (#493)
- support CommonMark autolinks (#492)
- support indented code blocks (#488)
- support setext headings (#487)

### Bug Fixes

- stop hanging on whitespace-only input (#509)
- reach full CommonMark 0.31.2 conformance (#504)
- list looseness, marker indent limits, deep laziness (#503)
- preserve tab stops when stripping list and quote markers (#502)
- enforce the spec grammar for inline raw HTML (#501)
- forbid nested links and flatten image alt text (#498)
- ATX heading details, fence info rules, hr precedence (#497)
- align list item structure with CommonMark (#496)
- implement emphasis via the CommonMark delimiter stack (#495)
- parse code spans with multi-backtick delimiters (#491)
- render tight lists without paragraph wrappers (#490)
- handle hard and soft line break whitespace (#489)
- parse inline link destinations and titles per spec (#486)
- stop panicking on backslash before multibyte chars (#485)

## [2.79.0] - 2026-07-17

## [2.78.1] - 2026-07-17

### Bug Fixes

- align table rendering with GFM (#482)
- configure npm release authentication (#481)

## [2.78.0] - 2026-07-15

### Features

- fetch static tweet content (#479)

### Bug Fixes

- forward autolinks option (#478)
- preserve escaped table pipes (#476)
- derive code block gradient color (#477)
- make editor publishing idempotent
- authenticate npm release jobs

## [2.77.0] - 2026-07-13

### Bug Fixes

- repair API docs and playground assets
- support older glibc and musl napi builds (#460)
- harden publish workflow

## [2.76.0] - 2026-07-01

### Features

- add markdown collection queries (#450)

### Bug Fixes

- export declared wrapper functions (#458)
- unwrap default export of ESM-only rehype plugins in CJS build (#452)
- publish mdast before dependent crates
- handle IME search and crate publish order (#447)

### Documentation

- update collection API reference
- document release operations

## [2.75.1] - 2026-06-24

### Bug Fixes

- unwrap default export of ESM-only rehype plugins in CJS build (#452)

### Documentation

- update collection API reference
- document release operations

## [2.75.0] - 2026-06-23

### Features

- add markdown collection queries (#450)

### Bug Fixes

- handle IME search and crate publish order (#447)
- prevent last mobile menu item from being hidden behind the footer (#440)
- restore main workflow checks (#446)

## [2.74.0] - 2026-06-23

### Features

- add framework markdown render utilities
- wire textlint editor integration (#426)
- support jsdoc throws tags (#374)
- persist sticky sidebar state (#371)
- support flattened single entry roots (#361)
- opt-in incremental markdown parsing/rendering (#357)
- render jsdoc member default values (#356)
- add document highlights for matching link targets (#355)
- add smart selection ranges (expand selection) (#350)
- add document links for Markdown links and images (#344)
- add folding ranges for headings, code blocks, and frontmatter (#343)
- support NAPI docs options (#339)
- add renderGeneratedBy option (#335)
- add JS/TS docs-generator profiling mode (#309)
- add sort, sortEntryPoints, and kindSortOrder organization options (#307)
- add groupOrder option to control typedoc section and nav group order (#299)
- add renderStats option to omit generated markdown stats summaries (#298)
- add Markdown display formats (#284)
- add vitest docs test harness (#271)
- add opt-in type parameter docs (#272)
- add opt-in content transforms (#265)
- add pure markdown render mode via renderStyle option (#261)
- package-manager install tabs with opt-in synced groups (#257)
- complete typedoc path strategy support (#214)
- autolink bare URLs in text (#205)
- scaffold crate (#196)
- preview HMR push channel (#192)
- on-save LSP sidecar with opt-in command override (#197)
- component name + attribute completion via registry (#195)
- new crate, LSP diagnostics, CLI (#193)
- asset path completion inside link/image openers (#194)
- support clean URLs in generated Markdown links (#187)

### Bug Fixes

- prevent last mobile menu item from being hidden behind the footer (#440)
- restore main workflow checks (#446)
- generate valid docs nav TypeScript (#436)
- use crates.io environment for publishing (#373)
- lower linux x64 binding glibc baseline (#369)
- detect helper-based cargo publish targets (#362)
- preserve napi declaration docs (#359)
- allow media embeds through sanitizer (#342)
- render nested HTML member formats (#338)
- avoid duplicate property returns (#337)
- strip JSDoc from type alias signatures (#336)
- omit empty type parameter descriptions (#334)
- resolve intersection callable aliases (#333)
- merge destructured param docs (#332)
- suppress property returns sections (#331)
- render member type parameters (#330)
- expand object literal params (#329)
- avoid escaping return union pipes (#328)
- preserve function type alias metadata (#326)
- preserve function-valued property types (#325)
- render TypeScript index signatures (#324)
- render class method details (#323)
- render return type literal members (#322)
- collapse multiline type params (#321)
- do not double-wrap mixed markdown @example bodies in a code fence (#320)
- use entry source path for typedoc module index source link (#308)
- never link TypeScript primitive types in annotations (#306)
- link known symbols inside rendered type annotations (#305)
- drop redundant Kind column from named member tables (#304)
- sort class/interface/type members alphabetically to match typedoc (#303)
- sort and dedupe typedoc nav leaf entries to match markdown order (#302)
- bring html render style to feature parity with markdown (#300)
- render all overload call signatures on typedoc symbol pages (#297)
- render @since and @version as a Since section in markdown output (#296)
- include declaration kind in typedoc symbol page H1 titles (#294)
- render @experimental and @deprecated as GitHub alerts in markdown output (#293)
- render module-level examples (#292)
- preserve typedoc module names (#283)
- format module index references as typedoc-style heading entries (#282)
- render typedoc module index members as compact tables instead of bullet lists (#281)
- emit one canonical typedoc page per symbol for cross-entrypoint re-exports (#280)
- render pure markdown sections as sequential headings instead of bold paragraphs (#275)
- extract module description without @module and across split header comments (#274)
- drop source links for external dependency symbols (#270)
- carry module-level @module description through to generated output (#268)
- deploy docs from void root
- restore Bun.markdown row in PR benchmark (#258)
- remove needless raw string hashes in tabs tests
- support typedoc markdown paths (#209)
- render JSDoc inline links (#204)
- document local entrypoint exports (#199)
- extract external re-export docs (#198)

### Performance

- append Markdown table cells directly instead of per-cell Strings (#319)
- extract docs during the export-graph walk to avoid a second parse (#318)
- reduce TypeDoc render allocations (symbol map + list rows) (#317)
- skip raw JSDoc text and param formatting on normalize paths (#316)
- reuse the OXC arena allocator across files (#314)
- borrow instead of allocate in doc-text/link processing (#315)
- reduce markdown renderer allocations (#295)
- fast-path block dispatch (#290)
- fast-path simple list items (#289)
- optimize Rust hot paths and release profiles (#287)
- optimize html block parsing (#286)
- optimize docs markdown rendering (#285)
- debug-build NAPI smoke and cache rendering browsers (#263)
- lazily bucket members and drop format! in pure markdown renderer (#262)
- search runtime (#241)
- borrow frontmatter content and move the autolink patterns (#235)
- resolve spellcheck issue lines via binary search (#236)
- gate text autolinking on the cached autolink_index (#234)
- drop redundant allocations in slugify and the YouTube embed (#233)
- cut per-symbol allocations on the generation path (#232)
- tighten leaf/list/fenced block scans (#231)
- SIMD-accelerate inline scanning with memchr (#230)
- hoist per-page constant work out of the page loop (#227)
- memoize per-doc scopes and the prefix-scan vocabulary (#228)
- build the autolink first-byte index once per render (#225)
- cache sort keys and bucket members lazily (#226)
- skip redundant block dispatch on a paragraph's first line (#222)
- SIMD-accelerate the static embed transforms (#224)
- port the tabs embed transform to Rust (#221)
- port the YouTube embed transform to Rust (#220)
- skip no-op rehype round-trips and redundant per-page work (#218)
- skip non-URL text in autolink scan via memchr (#217)
- optimize release profile (#202)
- add Allocator::for_source_len, use it across LSP + NAPI (#190)
- fast-path text in inline dispatch, pre-size heading scratch (#188)
- reuse parsed list lines (#184)
- scan safe urls in chunks (#183)
- write numeric attrs without strings (#182)
- avoid unused link url allocations (#181)
- write duplicate toc id suffixes in place (#180)
- avoid duplicate toc slug clones (#179)
- avoid inline toc entry clones (#178)
- avoid temporary table row allocations (#177)
- write heading id directly to output, skip callout alloc (#173) (#174)

### Refactoring

- move framework codegen behind feature flag (#438)
- split napi logic into core crates (#435)
- split final oversized rust files
- split wasm modules
- split link checker modules
- split search query tests
- split remaining napi modules (#421)
- split parser modules
- split i18n modules
- split napi transform helpers
- split napi lint sanitize modules
- split profile cli modules
- split profiler modules
- split renderer tests
- split ssg html rendering
- split docs export graph
- split docs markdown pure renderer
- split docs markdown html renderer
- split docs markdown pages
- split docs extractor visitor
- split napi lint helpers
- split napi emoji lookup
- split napi mdast raw serialization
- split napi transform bindings
- split napi docs bindings
- split napi pm helpers
- split napi feature helpers
- split docs graph export helpers
- split docs graph entrypoint helpers
- split docs graph resolver
- split docs pure member rendering
- split docs html member rendering
- split docs markdown linking helpers
- split docs extractor driver helpers
- split docs markdown metadata helpers
- split docs markdown core helpers
- split docs markdown renderers
- split docs extractor and markdown tests
- split docs data nav normalize modules
- split docs graph tests
- split docs public models
- split ssg route and asset helpers (#386)
- split napi feature helpers (#385)
- split ssg html modules (#384)
- split docs crate helpers (#383)
- split extractor tag helpers
- split markdown ordering helpers (#381)
- split docs Rust modules (#379)
- split GitHub embed plugin (#378)
- use compact strings for small state (#377)
- prefer fx hash collections (#376)
- add defaults for docs fixtures (#375)
- split large binding and markdown test modules (#358)
- split html renderer modules (#266)
- split long implementations (#203)
- move VitePress frontmatter normalization to Rust (#186)
- move docs generation output into rust (#185)

### Documentation

- add kazupon credits summary (#367)
- add builtin examples and framework tests (#360)
- document optimization hot paths (#291)
- expand built-in feature and Void deploy guides (#269)
- format generated API reference
- refresh generated API reference
- add an MDX & Components guide (#240)
- add JSDoc API-docs and i18n guides (#239)
- document dark mode, embed slots, social icons, custom CSS (#238)
- update benchmarks
- add editor extension roadmap (#189)

## [2.73.0] - 2026-06-22

### Features

- add framework markdown render utilities
- wire textlint editor integration (#426)

### Bug Fixes

- generate valid docs nav TypeScript (#436)

### Refactoring

- move framework codegen behind feature flag (#438)
- split napi logic into core crates (#435)
- split final oversized rust files
- split wasm modules
- split link checker modules
- split search query tests
- split remaining napi modules (#421)
- split parser modules
- split i18n modules
- split napi transform helpers
- split napi lint sanitize modules
- split profile cli modules
- split profiler modules
- split renderer tests
- split ssg html rendering
- split docs export graph
- split docs markdown pure renderer
- split docs markdown html renderer
- split docs markdown pages
- split docs extractor visitor
- split napi lint helpers
- split napi emoji lookup
- split napi mdast raw serialization
- split napi transform bindings
- split napi docs bindings
- split napi pm helpers
- split napi feature helpers
- split docs graph export helpers
- split docs graph entrypoint helpers
- split docs graph resolver
- split docs pure member rendering
- split docs html member rendering
- split docs markdown linking helpers
- split docs extractor driver helpers
- split docs markdown metadata helpers
- split docs markdown core helpers
- split docs markdown renderers
- split docs extractor and markdown tests
- split docs data nav normalize modules
- split docs graph tests
- split docs public models
- split ssg route and asset helpers (#386)
- split napi feature helpers (#385)
- split ssg html modules (#384)
- split docs crate helpers (#383)
- split extractor tag helpers
- split markdown ordering helpers (#381)
- split docs Rust modules (#379)
- split GitHub embed plugin (#378)

## [2.72.0] - 2026-06-21

### Features

- add framework markdown render utilities
- wire textlint editor integration (#426)
- support jsdoc throws tags (#374)
- persist sticky sidebar state (#371)
- support flattened single entry roots (#361)
- opt-in incremental markdown parsing/rendering (#357)
- render jsdoc member default values (#356)
- add document highlights for matching link targets (#355)
- add smart selection ranges (expand selection) (#350)

### Bug Fixes

- generate valid docs nav TypeScript (#436)
- use crates.io environment for publishing (#373)
- lower linux x64 binding glibc baseline (#369)
- detect helper-based cargo publish targets (#362)
- preserve napi declaration docs (#359)

### Refactoring

- move framework codegen behind feature flag (#438)
- split napi logic into core crates (#435)
- split final oversized rust files
- split wasm modules
- split link checker modules
- split search query tests
- split remaining napi modules (#421)
- split parser modules
- split i18n modules
- split napi transform helpers
- split napi lint sanitize modules
- split profile cli modules
- split profiler modules
- split renderer tests
- split ssg html rendering
- split docs export graph
- split docs markdown pure renderer
- split docs markdown html renderer
- split docs markdown pages
- split docs extractor visitor
- split napi lint helpers
- split napi emoji lookup
- split napi mdast raw serialization
- split napi transform bindings
- split napi docs bindings
- split napi pm helpers
- split napi feature helpers
- split docs graph export helpers
- split docs graph entrypoint helpers
- split docs graph resolver
- split docs pure member rendering
- split docs html member rendering
- split docs markdown linking helpers
- split docs extractor driver helpers
- split docs markdown metadata helpers
- split docs markdown core helpers
- split docs markdown renderers
- split docs extractor and markdown tests
- split docs data nav normalize modules
- split docs graph tests
- split docs public models
- split ssg route and asset helpers (#386)
- split napi feature helpers (#385)
- split ssg html modules (#384)
- split docs crate helpers (#383)
- split extractor tag helpers
- split markdown ordering helpers (#381)
- split docs Rust modules (#379)
- split GitHub embed plugin (#378)
- use compact strings for small state (#377)
- prefer fx hash collections (#376)
- add defaults for docs fixtures (#375)
- split large binding and markdown test modules (#358)

### Documentation

- add kazupon credits summary (#367)
- add builtin examples and framework tests (#360)

## [2.71.0] - 2026-06-21

### Features

- add framework markdown render utilities
- wire textlint editor integration (#426)

### Bug Fixes

- generate valid docs nav TypeScript (#436)

### Refactoring

- split napi logic into core crates (#435)
- split final oversized rust files
- split wasm modules
- split link checker modules
- split search query tests
- split remaining napi modules (#421)
- split parser modules
- split i18n modules
- split napi transform helpers
- split napi lint sanitize modules
- split profile cli modules
- split profiler modules
- split renderer tests
- split ssg html rendering
- split docs export graph
- split docs markdown pure renderer
- split docs markdown html renderer
- split docs markdown pages
- split docs extractor visitor
- split napi lint helpers
- split napi emoji lookup
- split napi mdast raw serialization
- split napi transform bindings
- split napi docs bindings
- split napi pm helpers
- split napi feature helpers
- split docs graph export helpers
- split docs graph entrypoint helpers
- split docs graph resolver
- split docs pure member rendering
- split docs html member rendering
- split docs markdown linking helpers
- split docs extractor driver helpers
- split docs markdown metadata helpers
- split docs markdown core helpers
- split docs markdown renderers
- split docs extractor and markdown tests
- split docs data nav normalize modules
- split docs graph tests
- split docs public models
- split ssg route and asset helpers (#386)
- split napi feature helpers (#385)
- split ssg html modules (#384)
- split docs crate helpers (#383)
- split extractor tag helpers
- split markdown ordering helpers (#381)
- split docs Rust modules (#379)
- split GitHub embed plugin (#378)

## [2.70.0] - 2026-06-11

### Features

- support jsdoc throws tags (#374)

### Refactoring

- use compact strings for small state (#377)
- prefer fx hash collections (#376)
- add defaults for docs fixtures (#375)

## [2.69.0] - 2026-06-11

### Features

- support jsdoc throws tags (#374)
- persist sticky sidebar state (#371)

### Bug Fixes

- use crates.io environment for publishing (#373)

## [2.68.0] - 2026-06-10

### Bug Fixes

- use crates.io environment for publishing (#373)

## [2.67.0] - 2026-06-10

### Features

- persist sticky sidebar state (#371)
- support flattened single entry roots (#361)

### Bug Fixes

- lower linux x64 binding glibc baseline (#369)
- detect helper-based cargo publish targets (#362)
- preserve napi declaration docs (#359)

### Refactoring

- split large binding and markdown test modules (#358)

### Documentation

- add kazupon credits summary (#367)
- add builtin examples and framework tests (#360)

## [2.66.0] - 2026-06-10

### Bug Fixes

- lower linux x64 binding glibc baseline (#369)

### Documentation

- add kazupon credits summary (#367)

## [2.65.0] - 2026-06-09

### Features

- support flattened single entry roots (#361)

### Bug Fixes

- detect helper-based cargo publish targets (#362)
- preserve napi declaration docs (#359)

### Refactoring

- split large binding and markdown test modules (#358)

### Documentation

- add builtin examples and framework tests (#360)

## [2.64.0] - 2026-06-08

### Features

- opt-in incremental markdown parsing/rendering (#357)

## [2.63.0] - 2026-06-08

### Features

- render jsdoc member default values (#356)
- add document highlights for matching link targets (#355)
- add smart selection ranges (expand selection) (#350)
- add document links for Markdown links and images (#344)
- add folding ranges for headings, code blocks, and frontmatter (#343)

### Bug Fixes

- allow media embeds through sanitizer (#342)

## [2.62.0] - 2026-06-07

### Features

- add document links for Markdown links and images (#344)
- add folding ranges for headings, code blocks, and frontmatter (#343)
- support NAPI docs options (#339)
- add renderGeneratedBy option (#335)
- add JS/TS docs-generator profiling mode (#309)
- add sort, sortEntryPoints, and kindSortOrder organization options (#307)

### Bug Fixes

- allow media embeds through sanitizer (#342)
- render nested HTML member formats (#338)
- avoid duplicate property returns (#337)
- strip JSDoc from type alias signatures (#336)
- omit empty type parameter descriptions (#334)
- resolve intersection callable aliases (#333)
- merge destructured param docs (#332)
- suppress property returns sections (#331)
- render member type parameters (#330)
- expand object literal params (#329)
- avoid escaping return union pipes (#328)
- preserve function type alias metadata (#326)
- preserve function-valued property types (#325)
- render TypeScript index signatures (#324)
- render class method details (#323)
- render return type literal members (#322)
- collapse multiline type params (#321)
- do not double-wrap mixed markdown @example bodies in a code fence (#320)
- use entry source path for typedoc module index source link (#308)

### Performance

- append Markdown table cells directly instead of per-cell Strings (#319)
- extract docs during the export-graph walk to avoid a second parse (#318)
- reduce TypeDoc render allocations (symbol map + list rows) (#317)
- skip raw JSDoc text and param formatting on normalize paths (#316)
- reuse the OXC arena allocator across files (#314)
- borrow instead of allocate in doc-text/link processing (#315)

## [2.61.0] - 2026-06-06

### Features

- support NAPI docs options (#339)

### Bug Fixes

- render nested HTML member formats (#338)

## [2.60.0] - 2026-06-06

## [2.59.0] - 2026-06-06

### Features

- add renderGeneratedBy option (#335)

### Bug Fixes

- avoid duplicate property returns (#337)
- strip JSDoc from type alias signatures (#336)
- omit empty type parameter descriptions (#334)

## [2.58.0] - 2026-06-06

### Features

- add renderGeneratedBy option (#335)

### Bug Fixes

- avoid duplicate property returns (#337)
- strip JSDoc from type alias signatures (#336)
- omit empty type parameter descriptions (#334)

## [2.57.0] - 2026-06-05

### Bug Fixes

- resolve intersection callable aliases (#333)
- merge destructured param docs (#332)
- suppress property returns sections (#331)

## [2.56.0] - 2026-06-05

### Bug Fixes

- render member type parameters (#330)
- expand object literal params (#329)
- avoid escaping return union pipes (#328)

## [2.55.0] - 2026-06-05

### Bug Fixes

- preserve function type alias metadata (#326)
- preserve function-valued property types (#325)
- render TypeScript index signatures (#324)
- render class method details (#323)
- render return type literal members (#322)
- collapse multiline type params (#321)
- do not double-wrap mixed markdown @example bodies in a code fence (#320)

## [2.54.0] - 2026-06-04

### Features

- add JS/TS docs-generator profiling mode (#309)

### Performance

- append Markdown table cells directly instead of per-cell Strings (#319)
- extract docs during the export-graph walk to avoid a second parse (#318)
- reduce TypeDoc render allocations (symbol map + list rows) (#317)
- skip raw JSDoc text and param formatting on normalize paths (#316)
- reuse the OXC arena allocator across files (#314)
- borrow instead of allocate in doc-text/link processing (#315)

## [2.53.0] - 2026-06-04

## [2.52.0] - 2026-06-04

## [2.51.0] - 2026-06-04

### Features

- add sort, sortEntryPoints, and kindSortOrder organization options (#307)

### Bug Fixes

- use entry source path for typedoc module index source link (#308)

## [2.50.0] - 2026-06-03

### Features

- add groupOrder option to control typedoc section and nav group order (#299)

### Bug Fixes

- never link TypeScript primitive types in annotations (#306)
- link known symbols inside rendered type annotations (#305)
- drop redundant Kind column from named member tables (#304)
- sort class/interface/type members alphabetically to match typedoc (#303)
- sort and dedupe typedoc nav leaf entries to match markdown order (#302)
- bring html render style to feature parity with markdown (#300)

## [2.49.0] - 2026-06-03

### Bug Fixes

- link known symbols inside rendered type annotations (#305)

## [2.48.0] - 2026-06-03

### Bug Fixes

- drop redundant Kind column from named member tables (#304)

## [2.47.0] - 2026-06-03

### Bug Fixes

- sort class/interface/type members alphabetically to match typedoc (#303)
- sort and dedupe typedoc nav leaf entries to match markdown order (#302)

## [2.46.0] - 2026-06-03

### Features

- add groupOrder option to control typedoc section and nav group order (#299)
- add renderStats option to omit generated markdown stats summaries (#298)

### Bug Fixes

- bring html render style to feature parity with markdown (#300)
- render all overload call signatures on typedoc symbol pages (#297)

## [2.45.0] - 2026-06-03

### Features

- add renderStats option to omit generated markdown stats summaries (#298)

### Bug Fixes

- render all overload call signatures on typedoc symbol pages (#297)

## [2.44.0] - 2026-06-02

### Bug Fixes

- render @since and @version as a Since section in markdown output (#296)

### Performance

- reduce markdown renderer allocations (#295)

## [2.43.0] - 2026-06-02

### Bug Fixes

- include declaration kind in typedoc symbol page H1 titles (#294)
- render @experimental and @deprecated as GitHub alerts in markdown output (#293)

## [2.42.0] - 2026-06-02

### Features

- add Markdown display formats (#284)

### Bug Fixes

- render module-level examples (#292)
- preserve typedoc module names (#283)

### Performance

- fast-path block dispatch (#290)
- fast-path simple list items (#289)
- optimize Rust hot paths and release profiles (#287)
- optimize html block parsing (#286)
- optimize docs markdown rendering (#285)

### Documentation

- document optimization hot paths (#291)

## [2.41.0] - 2026-06-01

### Performance

- optimize Rust hot paths and release profiles (#287)
- optimize html block parsing (#286)
- optimize docs markdown rendering (#285)

## [2.40.0] - 2026-06-01

### Features

- add Markdown display formats (#284)

### Bug Fixes

- preserve typedoc module names (#283)
- format module index references as typedoc-style heading entries (#282)
- render typedoc module index members as compact tables instead of bullet lists (#281)
- emit one canonical typedoc page per symbol for cross-entrypoint re-exports (#280)

## [2.39.0] - 2026-06-01

### Bug Fixes

- format module index references as typedoc-style heading entries (#282)

## [2.38.0] - 2026-06-01

### Features

- add vitest docs test harness (#271)
- add opt-in type parameter docs (#272)
- add opt-in content transforms (#265)
- add pure markdown render mode via renderStyle option (#261)
- package-manager install tabs with opt-in synced groups (#257)

### Bug Fixes

- render typedoc module index members as compact tables instead of bullet lists (#281)
- emit one canonical typedoc page per symbol for cross-entrypoint re-exports (#280)
- render pure markdown sections as sequential headings instead of bold paragraphs (#275)
- extract module description without @module and across split header comments (#274)
- drop source links for external dependency symbols (#270)
- carry module-level @module description through to generated output (#268)
- deploy docs from void root
- restore Bun.markdown row in PR benchmark (#258)
- remove needless raw string hashes in tabs tests

### Performance

- debug-build NAPI smoke and cache rendering browsers (#263)
- lazily bucket members and drop format! in pure markdown renderer (#262)
- search runtime (#241)
- borrow frontmatter content and move the autolink patterns (#235)
- resolve spellcheck issue lines via binary search (#236)
- gate text autolinking on the cached autolink_index (#234)
- drop redundant allocations in slugify and the YouTube embed (#233)
- cut per-symbol allocations on the generation path (#232)
- tighten leaf/list/fenced block scans (#231)
- SIMD-accelerate inline scanning with memchr (#230)
- hoist per-page constant work out of the page loop (#227)
- memoize per-doc scopes and the prefix-scan vocabulary (#228)
- build the autolink first-byte index once per render (#225)
- cache sort keys and bucket members lazily (#226)
- skip redundant block dispatch on a paragraph's first line (#222)
- SIMD-accelerate the static embed transforms (#224)

### Refactoring

- split html renderer modules (#266)

### Documentation

- expand built-in feature and Void deploy guides (#269)
- format generated API reference
- refresh generated API reference
- add an MDX & Components guide (#240)
- add JSDoc API-docs and i18n guides (#239)
- document dark mode, embed slots, social icons, custom CSS (#238)

## [2.37.0] - 2026-06-01

### Features

- add vitest docs test harness (#271)
- add opt-in type parameter docs (#272)
- add opt-in content transforms (#265)
- add pure markdown render mode via renderStyle option (#261)
- package-manager install tabs with opt-in synced groups (#257)

### Bug Fixes

- render typedoc module index members as compact tables instead of bullet lists (#281)
- emit one canonical typedoc page per symbol for cross-entrypoint re-exports (#280)
- render pure markdown sections as sequential headings instead of bold paragraphs (#275)
- extract module description without @module and across split header comments (#274)
- drop source links for external dependency symbols (#270)
- carry module-level @module description through to generated output (#268)
- deploy docs from void root
- restore Bun.markdown row in PR benchmark (#258)
- remove needless raw string hashes in tabs tests

### Performance

- debug-build NAPI smoke and cache rendering browsers (#263)
- lazily bucket members and drop format! in pure markdown renderer (#262)
- search runtime (#241)
- borrow frontmatter content and move the autolink patterns (#235)
- resolve spellcheck issue lines via binary search (#236)
- gate text autolinking on the cached autolink_index (#234)
- drop redundant allocations in slugify and the YouTube embed (#233)
- cut per-symbol allocations on the generation path (#232)
- tighten leaf/list/fenced block scans (#231)
- SIMD-accelerate inline scanning with memchr (#230)
- hoist per-page constant work out of the page loop (#227)
- memoize per-doc scopes and the prefix-scan vocabulary (#228)
- build the autolink first-byte index once per render (#225)
- cache sort keys and bucket members lazily (#226)
- skip redundant block dispatch on a paragraph's first line (#222)
- SIMD-accelerate the static embed transforms (#224)

### Refactoring

- split html renderer modules (#266)

### Documentation

- expand built-in feature and Void deploy guides (#269)
- format generated API reference
- refresh generated API reference
- add an MDX & Components guide (#240)
- add JSDoc API-docs and i18n guides (#239)
- document dark mode, embed slots, social icons, custom CSS (#238)

## [2.36.0] - 2026-05-31

### Bug Fixes

- render pure markdown sections as sequential headings instead of bold paragraphs (#275)

## [2.35.0] - 2026-05-31

### Bug Fixes

- extract module description without @module and across split header comments (#274)

## [2.34.0] - 2026-05-31

### Features

- add vitest docs test harness (#271)
- add opt-in type parameter docs (#272)

## [2.33.0] - 2026-05-31

### Bug Fixes

- drop source links for external dependency symbols (#270)

## [2.32.0] - 2026-05-31

### Features

- add opt-in content transforms (#265)

### Bug Fixes

- carry module-level @module description through to generated output (#268)
- deploy docs from void root

### Performance

- debug-build NAPI smoke and cache rendering browsers (#263)

### Refactoring

- split html renderer modules (#266)

### Documentation

- expand built-in feature and Void deploy guides (#269)
- format generated API reference
- refresh generated API reference

## [2.31.0] - 2026-05-31

### Features

- add opt-in content transforms (#265)

### Bug Fixes

- deploy docs from void root

### Performance

- debug-build NAPI smoke and cache rendering browsers (#263)

## [2.30.0] - 2026-05-30

### Performance

- lazily bucket members and drop format! in pure markdown renderer (#262)

## [2.29.0] - 2026-05-30

### Features

- add pure markdown render mode via renderStyle option (#261)

## [2.28.0] - 2026-05-30

### Features

- package-manager install tabs with opt-in synced groups (#257)

### Bug Fixes

- restore Bun.markdown row in PR benchmark (#258)

## [2.27.0] - 2026-05-30

### Bug Fixes

- remove needless raw string hashes in tabs tests

### Performance

- search runtime (#241)
- borrow frontmatter content and move the autolink patterns (#235)
- resolve spellcheck issue lines via binary search (#236)
- gate text autolinking on the cached autolink_index (#234)
- drop redundant allocations in slugify and the YouTube embed (#233)
- cut per-symbol allocations on the generation path (#232)
- tighten leaf/list/fenced block scans (#231)
- SIMD-accelerate inline scanning with memchr (#230)
- hoist per-page constant work out of the page loop (#227)
- memoize per-doc scopes and the prefix-scan vocabulary (#228)
- build the autolink first-byte index once per render (#225)
- cache sort keys and bucket members lazily (#226)
- skip redundant block dispatch on a paragraph's first line (#222)
- SIMD-accelerate the static embed transforms (#224)

### Documentation

- add an MDX & Components guide (#240)
- add JSDoc API-docs and i18n guides (#239)
- document dark mode, embed slots, social icons, custom CSS (#238)

## [2.26.0] - 2026-05-29

### Performance

- port the tabs embed transform to Rust (#221)
- port the YouTube embed transform to Rust (#220)
- skip no-op rehype round-trips and redundant per-page work (#218)
- skip non-URL text in autolink scan via memchr (#217)

## [2.25.0] - 2026-05-29

## [2.24.0] - 2026-05-29

## [2.23.0] - 2026-05-29

### Features

- complete typedoc path strategy support (#214)
- autolink bare URLs in text (#205)

### Bug Fixes

- support typedoc markdown paths (#209)
- render JSDoc inline links (#204)

## [2.22.0] - 2026-05-28

### Features

- scaffold crate (#196)

### Bug Fixes

- document local entrypoint exports (#199)

### Refactoring

- split long implementations (#203)

### Documentation

- update benchmarks

## [2.21.0] - 2026-05-28

### Performance

- optimize release profile (#202)

## [2.20.0] - 2026-05-27

### Features

- preview HMR push channel (#192)
- on-save LSP sidecar with opt-in command override (#197)
- component name + attribute completion via registry (#195)
- new crate, LSP diagnostics, CLI (#193)
- asset path completion inside link/image openers (#194)
- support clean URLs in generated Markdown links (#187)

### Bug Fixes

- extract external re-export docs (#198)

### Performance

- add Allocator::for_source_len, use it across LSP + NAPI (#190)
- fast-path text in inline dispatch, pre-size heading scratch (#188)
- reuse parsed list lines (#184)
- scan safe urls in chunks (#183)
- write numeric attrs without strings (#182)
- avoid unused link url allocations (#181)
- write duplicate toc id suffixes in place (#180)
- avoid duplicate toc slug clones (#179)
- avoid inline toc entry clones (#178)
- avoid temporary table row allocations (#177)
- write heading id directly to output, skip callout alloc (#173) (#174)

### Refactoring

- move VitePress frontmatter normalization to Rust (#186)
- move docs generation output into rust (#185)

### Documentation

- add editor extension roadmap (#189)

## [2.19.0] - 2026-05-26

### Features

- support clean URLs in generated Markdown links (#187)
- add allocation and timing profiling mode (#163)
- expose and render API members (#160)
- filter internal declarations (#156)
- resolve entrypoint export graph (#158)
- extract file-level module jsdoc (#157)
- extract plain variable declarations (#155)
- add component checker diagnostics
- add builtin open graph embeds (#101)
- add builtin github embeds (#99)
- support mdx content files (#98)
- migration path (#39)
- mdast js plugin (#40)
- add Intl localization helpers (#87)
- add runtime path helpers (#88)
- support sidebar config (#86)
- support custom social links (#85)
- support git last updated (#84)
- render inline toc directive (#83)
- render toc outline in ssg theme (#82)
- add heading anchor ids (#80)
- use ox_jsdoc for docs generation (#69)
- add pull request benchmark comments (#64)
- unify ox content lsp and i18n tooling (#51)
- configurable markdown linting (#49)
- wasm (#46)
- generated docs UX and scoped search (#44)
- code highlighting (#42)

### Bug Fixes

- remove panic-prone runtime paths (#171)
- improve docs hero, search, and source links (#169)
- render docs assets in CI
- align vite-plus-core catalog with vite-plus (#146)
- protect public export surface
- escape bare page titles
- render list item fenced code as blocks
- add spacing below expanded docs entries (#134)
- harden embed inputs (#89)
- render inline raw html (#79)
- terminate html blocks on blank lines (#78)
- apply base to markdown paths (#77)
- pin deploy workflow actions (#76)
- pin benchmark workflow actions (#75)
- pin ci workflow actions (#74)
- harden publish workflow (#73)
- parse napi frontmatter with yaml (#72)
- report benchmark time and base speed (#71)
- harden renderer urls and workflows (#70)
- publish wasm package via npm (#48)
- publish wasm package via npm (#47)
- text autosizing
- ci

### Performance

- reuse parsed list lines (#184)
- scan safe urls in chunks (#183)
- write numeric attrs without strings (#182)
- avoid unused link url allocations (#181)
- write duplicate toc id suffixes in place (#180)
- avoid duplicate toc slug clones (#179)
- avoid inline toc entry clones (#178)
- avoid temporary table row allocations (#177)
- write heading id directly to output, skip callout alloc (#173) (#174)
- arena strings, dispatch cache, fewer heading allocs (#172)
- byte-level fast paths and zero-copy hot spots (#164)
- batch-parse JSDoc comments in extractor (#111)
- reduce search query allocations (#97)
- speed up markdown render benchmark (#55)

### Refactoring

- move VitePress frontmatter normalization to Rust (#186)
- move docs generation output into rust (#185)
- centralize metadata in Rust
- move i18n project checks into napi (#109)
- move bare ssg html into rust (#110)
- type search module options (#108)
- write search index in rust (#107)
- build search index in rust (#106)
- move docs and ssg helpers to rust (#105)
- remove mod.rs module roots (#104)
- move docs nav generation to Rust (#96)
- move search runtime generation to Rust (#95)
- move SSG routing helpers to Rust (#94)
- move SSG asset externalization to Rust (#93)
- move docs normalization to Rust (#92)
- move i18n runtime generation to Rust (#90)

### Documentation

- separate user guide and advanced docs
- expand performance documentation (#167)
- update architecture overview (#166)
- add community credits (@kazupon)
- add security policy (#126)
- add contributing guide (#127)
- publish md4x benchmark results (#54)

## [2.18.0] - 2026-05-25

### Bug Fixes

- remove panic-prone runtime paths (#171)
- improve docs hero, search, and source links (#169)
- render docs assets in CI

### Performance

- arena strings, dispatch cache, fewer heading allocs (#172)

### Documentation

- separate user guide and advanced docs
- expand performance documentation (#167)
- update architecture overview (#166)

## [2.17.0] - 2026-05-25

## [2.16.0] - 2026-05-25

### Performance

- byte-level fast paths and zero-copy hot spots (#164)

### Documentation

- add community credits (@kazupon)

## [2.15.0] - 2026-05-25

### Features

- add allocation and timing profiling mode (#163)
- expose and render API members (#160)

## [2.14.0] - 2026-05-25

### Features

- filter internal declarations (#156)
- resolve entrypoint export graph (#158)
- extract file-level module jsdoc (#157)
- extract plain variable declarations (#155)
- add component checker diagnostics
- add builtin open graph embeds (#101)
- add builtin github embeds (#99)
- support mdx content files (#98)
- migration path (#39)
- mdast js plugin (#40)
- add Intl localization helpers (#87)
- add runtime path helpers (#88)
- support sidebar config (#86)
- support custom social links (#85)
- support git last updated (#84)
- render inline toc directive (#83)
- render toc outline in ssg theme (#82)
- add heading anchor ids (#80)
- use ox_jsdoc for docs generation (#69)
- add pull request benchmark comments (#64)
- unify ox content lsp and i18n tooling (#51)
- configurable markdown linting (#49)
- wasm (#46)
- generated docs UX and scoped search (#44)
- code highlighting (#42)

### Bug Fixes

- align vite-plus-core catalog with vite-plus (#146)
- protect public export surface
- escape bare page titles
- render list item fenced code as blocks
- add spacing below expanded docs entries (#134)
- harden embed inputs (#89)
- render inline raw html (#79)
- terminate html blocks on blank lines (#78)
- apply base to markdown paths (#77)
- pin deploy workflow actions (#76)
- pin benchmark workflow actions (#75)
- pin ci workflow actions (#74)
- harden publish workflow (#73)
- parse napi frontmatter with yaml (#72)
- report benchmark time and base speed (#71)
- harden renderer urls and workflows (#70)
- publish wasm package via npm (#48)
- publish wasm package via npm (#47)
- text autosizing
- ci

### Performance

- batch-parse JSDoc comments in extractor (#111)
- reduce search query allocations (#97)
- speed up markdown render benchmark (#55)

### Refactoring

- centralize metadata in Rust
- move i18n project checks into napi (#109)
- move bare ssg html into rust (#110)
- type search module options (#108)
- write search index in rust (#107)
- build search index in rust (#106)
- move docs and ssg helpers to rust (#105)
- remove mod.rs module roots (#104)
- move docs nav generation to Rust (#96)
- move search runtime generation to Rust (#95)
- move SSG routing helpers to Rust (#94)
- move SSG asset externalization to Rust (#93)
- move docs normalization to Rust (#92)
- move i18n runtime generation to Rust (#90)

### Documentation

- add security policy (#126)
- add contributing guide (#127)
- publish md4x benchmark results (#54)

## [2.13.0] - 2026-05-24

### Bug Fixes

- align vite-plus-core catalog with vite-plus (#146)

## [2.12.0] - 2026-05-24

### Features

- add component checker diagnostics

### Bug Fixes

- protect public export surface
- escape bare page titles
- render list item fenced code as blocks
- add spacing below expanded docs entries (#134)

### Performance

- batch-parse JSDoc comments in extractor (#111)

### Refactoring

- centralize metadata in Rust
- move i18n project checks into napi (#109)
- move bare ssg html into rust (#110)
- type search module options (#108)
- write search index in rust (#107)
- build search index in rust (#106)
- move docs and ssg helpers to rust (#105)
- remove mod.rs module roots (#104)

### Documentation

- add security policy (#126)
- add contributing guide (#127)

## [2.11.0] - 2026-05-16

### Features

- add builtin open graph embeds (#101)
- add builtin github embeds (#99)
- support mdx content files (#98)

## [2.10.0] - 2026-05-16

### Features

- migration path (#39)
- mdast js plugin (#40)

## [2.9.0] - 2026-05-16

### Performance

- reduce search query allocations (#97)

### Refactoring

- move docs nav generation to Rust (#96)
- move search runtime generation to Rust (#95)
- move SSG routing helpers to Rust (#94)
- move SSG asset externalization to Rust (#93)
- move docs normalization to Rust (#92)
- move i18n runtime generation to Rust (#90)

## [2.8.0] - 2026-05-16

### Features

- add Intl localization helpers (#87)
- add runtime path helpers (#88)

### Bug Fixes

- harden embed inputs (#89)

## [2.7.0] - 2026-05-16

### Features

- support sidebar config (#86)
- support custom social links (#85)
- support git last updated (#84)
- render inline toc directive (#83)
- render toc outline in ssg theme (#82)
- add heading anchor ids (#80)

### Bug Fixes

- render inline raw html (#79)
- terminate html blocks on blank lines (#78)
- apply base to markdown paths (#77)
- pin deploy workflow actions (#76)
- pin benchmark workflow actions (#75)
- pin ci workflow actions (#74)
- harden publish workflow (#73)
- parse napi frontmatter with yaml (#72)
- report benchmark time and base speed (#71)
- harden renderer urls and workflows (#70)

## [2.6.0] - 2026-05-16

### Features

- use ox_jsdoc for docs generation (#69)
- add pull request benchmark comments (#64)

## [2.5.0] - 2026-05-07

### Performance

- speed up markdown render benchmark (#55)

### Documentation

- publish md4x benchmark results (#54)

## [2.4.0] - 2026-04-23

### Features

- unify ox content lsp and i18n tooling (#51)
- configurable markdown linting (#49)
- wasm (#46)

### Bug Fixes

- publish wasm package via npm (#48)
- publish wasm package via npm (#47)

## [2.3.0] - 2026-04-22

### Features

- wasm (#46)
- generated docs UX and scoped search (#44)
- code highlighting (#42)

### Bug Fixes

- text autosizing
- ci

## [2.2.0] - 2026-04-22

### Bug Fixes

- text autosizing

## [2.1.0] - 2026-04-22

## [2.0.0] - 2026-04-22

## [1.1.0] - 2026-04-21

### Features

- generated docs UX and scoped search (#44)
- code highlighting (#42)

## [1.0.0-alpha.0] - 2026-03-12

### Performance

- chunking common js/css assets (#36)

## [0.17.0] - 2026-03-12

## [0.16.0] - 2026-03-07

### Features

- new playground (#35)

## [0.15.0] - 2026-03-07

### Features

- perf tuning and more compat for mdast (#34)

## [0.14.0] - 2026-03-01

### Features

- i18n (#32)

## [0.13.0] - 2026-03-01

## [0.12.0] - 2026-02-23

### Features

- dev server (#31)

## [0.11.0] - 2026-02-22

## [0.10.0] - 2026-02-22

### Features

- block quote

## [0.9.0] - 2026-02-22

### Bug Fixes

- vue scoped css on og image

## [0.8.0] - 2026-02-22

### Features

- render og with public dir
- open graph viewer (#30)

## [0.7.0] - 2026-02-22

### Features

- render og with public dir
- open graph viewer (#30)

## [0.6.0] - 2026-02-21

### Bug Fixes

- twitter open graph meta (#29)

## [0.5.0] - 2026-02-21

### Bug Fixes

- open graph meta (#28)

## [0.4.0] - 2026-02-21

### Bug Fixes

- publishing

## [0.3.0-alpha.22] - 2026-02-21

### Bug Fixes

- publishing

## [0.3.0-alpha.21] - 2026-02-21

### Bug Fixes

- publishing

## [0.3.0-alpha.20] - 2026-02-21

### Bug Fixes

- publishing

## [0.3.0-alpha.19] - 2026-02-21

### Bug Fixes

- publishing

## [0.3.0-alpha.18] - 2026-02-21

### Bug Fixes

- publishing

## [0.3.0-alpha.17] - 2026-02-21

## [0.3.0-alpha.16] - 2026-02-21

### Features

- og feature (#26)

### Bug Fixes

- publishing
- ci
- ci

## [0.3.0-alpha.15] - 2026-02-20

### Bug Fixes

- ci
- ci

## [0.3.0-alpha.14] - 2026-02-20

### Features

- og feature (#26)

## [0.3.0-alpha.13] - 2026-02-19

## [0.3.0-alpha.12] - 2026-02-19

## [0.3.0-alpha.11] - 2026-02-19

## [0.3.0-alpha.10] - 2026-02-19

### Features

- native plugin (#23)
- theme api (#22)

### Bug Fixes

- publishing
- load ox-content.node binary name for napi-rs v3
- upgrade napi/napi-derive to v3 for index.d.ts generation
- remove optionalDependencies from source (added dynamically by napi pre-publish in CI)
- use --cross-compile instead of --zig for napi-rs v3
- publishing
- pass --no-sandbox to puppeteer for mermaid rendering in CI
- install chrome-headless-shell for mermaid-cli in CI
- type
- docs path

## [0.3.0-alpha.9] - 2026-02-10

### Bug Fixes

- publishing

## [0.3.0-alpha.8] - 2026-02-10

### Bug Fixes

- load ox-content.node binary name for napi-rs v3

## [0.3.0-alpha.7] - 2026-02-09

### Bug Fixes

- upgrade napi/napi-derive to v3 for index.d.ts generation
- remove optionalDependencies from source (added dynamically by napi pre-publish in CI)

## [0.3.0-alpha.6] - 2026-02-09

### Bug Fixes

- use --cross-compile instead of --zig for napi-rs v3

## [0.3.0-alpha.5] - 2026-02-09

### Features

- native plugin (#23)
- theme api (#22)

### Bug Fixes

- publishing
- pass --no-sandbox to puppeteer for mermaid rendering in CI
- install chrome-headless-shell for mermaid-cli in CI
- type
- docs path

## [0.3.0-alpha.4] - 2026-01-25

## [0.3.0-alpha.3] - 2026-01-25

### Features

- render content in markdown (#7)

## [0.3.0-alpha.2] - 2026-01-11

### Features

- use trusted publishing for crates.io

## [0.3.0-alpha.1] - 2026-01-11

## [0.3.0-alpha.0] - 2026-01-11

### Features

- search bar

### Bug Fixes

- ci
- ci

## [0.3.0] - 2026-01-08

## [0.2.0] - 2026-01-08

## [0.1.0] - 2026-01-08

### Features

- ssg and bench
- document generation (#3)
- unplugin
- docs
- docs
- docs
- other frameworks integration

### Bug Fixes

- fix map type in transform result
- resolve type errors in environment and transform
- add named exports for ESM compatibility
- `gen-source-docs` run script

### Documentation

- update README
