---
title: Changes in Ox Content 3.0
description: Release history for theme packages, complete MDX, Code Play, opt-in built-ins, and tree-sitter highlighting.
---

# Changes in Ox Content 3.0

[Ox Content 3.0.0](https://github.com/ubugeeei-prod/ox-content/releases/tag/v3.0.0) shipped on September 7, 2026.
This page records the [original release plan](https://github.com/ubugeeei-prod/ox-content/issues/699) and breaking changes.
For the current release, see [Getting Started](./getting-started.md).

| Pillar                      | Issue                                                          | Notes                                                                                                    |
| --------------------------- | -------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| Stable theme packages       | [#700](https://github.com/ubugeeei-prod/ox-content/issues/700) | Skins and color schemes become an official contract                                                      |
| Complete MDX support        | [#701](https://github.com/ubugeeei-prod/ox-content/issues/701) | JSX, imports, markdown-in-JSX; islands stay JS-free by default                                           |
| Code Play                   | [#648](https://github.com/ubugeeei-prod/ox-content/issues/648) | Linked pillar; see the [Code Play Roadmap](./code-play-roadmap.md)                                       |
| Built-in docs-site features | [#650](https://github.com/ubugeeei-prod/ox-content/issues/650) | Authoring, site outputs, theme chrome — default OFF                                                      |
| Tree-sitter highlighting    | [#702](https://github.com/ubugeeei-prod/ox-content/issues/702) | Landed in [#710](https://github.com/ubugeeei-prod/ox-content/pull/710); `highlight: true` is native only |

Also tracked elsewhere and not duplicated here:

- i18n / MF2 core: [#451](https://github.com/ubugeeei-prod/ox-content/issues/451)

## Breaking changes

- `highlightTheme` and `highlightLangs` go away. There is one highlighter.
- Languages with no tree-sitter grammar stay plain.
- Theme package peer ranges move to 3.x.
- Built-ins and Code Play do **not** turn on just because the major version
  changed. Each still needs an explicit install or option.
- `redirects.netlify` is removed. Use `provider: "netlify"` or omit
  `provider` so CI can detect Netlify / Cloudflare.

Syntax token CSS uses `--octc-syntax-*` custom properties on
`<pre class="ox-highlight css-variables">`. Color packages define the matching
`syntax-*` tokens.

## Built-ins

The feature list lives on the [Docs Site Feature Roadmap](./docs-site-feature-roadmap.md)
and in [#650](https://github.com/ubugeeei-prod/ox-content/issues/650).
