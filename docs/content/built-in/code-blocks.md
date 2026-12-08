---
title: Code Blocks
description: Syntax highlighting, code annotations, and code imports for fenced code blocks.
---

# Code Blocks

Three opt-in features extend fenced code blocks: tree-sitter syntax
highlighting (or optional Highlights), annotation syntax for highlighting and diff markers, and
importing snippets from real source files. This site enables all three, so
every example below is rendered live.

On-demand **Run** / **Typecheck** for samples is a separate package,
[`@ox-content/code-play`](../packages/code-play.md). It is not part of
`@ox-content/vite-plugin`. See the [Code Play example](../examples/code-play.md).

| Option            | Type                                 | Default |
| ----------------- | ------------------------------------ | ------- |
| `highlight`       | `boolean` / `HighlightOptions`       | `false` |
| `codeAnnotations` | `boolean` / `CodeAnnotationsOptions` | `false` |
| `codeImports`     | `boolean` / `CodeImportOptions`      | `false` |
| `codeGroups`      | `boolean` / `CodeGroupOptions`       | `false` |

## Syntax Highlighting

Highlighting is opt-in. When enabled, fenced blocks and language-tagged inline
code go through the native tree-sitter engine. Languages with no native
grammar stay as ordinary `<pre><code>` — they are not highlighted.
Adjacent formats without their own bundled grammar use best-effort aliases
when the existing grammar keeps source text safe: `jsonc` / `json5` /
`webmanifest` use JSON, `vue` / `angular` / `mdx` use HTML,
`flow` / `javascriptreact` use JavaScript, and `typescriptreact` uses TSX.
Tags that name a file with no syntax to speak of — `text`, `gitignore`,
`dockerignore`, `conf` — render as escaped plain text.

### Supported languages

Native grammars tokenize the fence tags below. Aliases in a cell resolve to
the same grammar.

| Language         | Fence tags                                                         |
| ---------------- | ------------------------------------------------------------------ |
| TypeScript       | `typescript`, `ts`, `cts`, `mts`                                   |
| TSX              | `tsx`, `typescriptreact`                                           |
| JavaScript       | `javascript`, `js`, `cjs`, `mjs`, `jsx`, `javascriptreact`, `flow` |
| JSON             | `json`, `jsonc`, `json5`, `webmanifest`                            |
| HTML             | `html`, `vue`, `angular`, `mdx`                                    |
| Svelte           | `svelte`                                                           |
| Astro            | `astro`                                                            |
| CSS              | `css`                                                              |
| SCSS             | `scss`                                                             |
| Less             | `less`                                                             |
| XML              | `xml`, `svg`, `xsl`, `xslt`, `rss`, `atom`, `plist`, `xsd`         |
| Markdown         | `markdown`, `md`                                                   |
| YAML             | `yaml`, `yml`                                                      |
| TOML             | `toml`                                                             |
| INI              | `ini`, `cfg`, `npmrc`, `editorconfig`, `gitconfig`                 |
| Properties       | `properties`, `dotenv`, `env`, `.env`                              |
| KDL              | `kdl`                                                              |
| Diff             | `diff`, `patch`, `udiff`                                           |
| Regex            | `regex`, `regexp`                                                  |
| Bash             | `bash`, `sh`, `shell`, `zsh`, `shellscript`                        |
| Fish             | `fish`                                                             |
| PowerShell       | `powershell`, `pwsh`, `ps1`, `psm1`                                |
| Batch            | `batch`, `bat`, `cmd`, `dosbatch`                                  |
| Nushell          | `nu`, `nushell`                                                    |
| Rust             | `rust`, `rs`                                                       |
| Go               | `go`, `golang`                                                     |
| C                | `c`, `h`                                                           |
| C++              | `cpp`, `c++`, `cc`, `hpp`, `cxx`                                   |
| Zig              | `zig`, `zon`                                                       |
| Assembly         | `asm`, `assembly`, `nasm`                                          |
| Python           | `python`, `py`                                                     |
| Ruby             | `ruby`, `rb`                                                       |
| PHP              | `php`                                                              |
| Perl             | `perl`, `pl`, `pm`                                                 |
| Lua              | `lua`                                                              |
| Luau             | `luau`                                                             |
| R                | `r`, `rscript`                                                     |
| MATLAB           | `matlab`, `octave`                                                 |
| Java             | `java`                                                             |
| Kotlin           | `kotlin`, `kt`                                                     |
| Scala            | `scala`, `sc`, `sbt`                                               |
| Groovy           | `groovy`, `gradle`                                                 |
| C#               | `csharp`, `cs`                                                     |
| Swift            | `swift`                                                            |
| Dart             | `dart`                                                             |
| Haskell          | `haskell`, `hs`                                                    |
| Elixir           | `elixir`, `ex`, `exs`                                              |
| Erlang           | `erlang`, `erl`, `hrl`                                             |
| Elm              | `elm`                                                              |
| Gleam            | `gleam`                                                            |
| Scheme           | `scheme`, `scm`                                                    |
| Emacs Lisp       | `elisp`, `emacs-lisp`, `el`                                        |
| Solidity         | `solidity`, `sol`                                                  |
| GDScript         | `gdscript`, `gd`                                                   |
| SQL              | `sql`                                                              |
| GraphQL          | `graphql`, `gql`                                                   |
| Prisma           | `prisma`                                                           |
| Protocol Buffers | `proto`, `protobuf`, `proto3`                                      |
| Dockerfile       | `dockerfile`, `docker`, `containerfile`                            |
| Nix              | `nix`                                                              |
| HCL              | `hcl`, `terraform`, `tf`, `tfvars`                                 |
| Bicep            | `bicep`                                                            |
| Starlark         | `starlark`, `bazel`, `bzl`                                         |
| Make             | `make`, `makefile`, `mk`                                           |
| CMake            | `cmake`                                                            |
| nginx            | `nginx`                                                            |
| pip requirements | `requirements`, `pip-requirements`                                 |
| Vimscript        | `vimscript`, `vim`                                                 |
| ERB              | `erb`, `rhtml`                                                     |
| EJS              | `ejs`                                                              |
| Jinja            | `jinja`, `jinja2`, `j2`, `nunjucks`, `njk`                         |
| HEEx             | `heex`                                                             |
| GLSL             | `glsl`                                                             |
| WGSL             | `wgsl`                                                             |

### Embedded languages

A block that holds more than one language is highlighted in each of them:

- **Single-file components.** In `vue`, `html` and `svelte` fences,
  `<script lang="ts">` is highlighted as TypeScript (`lang="tsx"` as TSX) and
  `<style lang="scss">` / `lang="less"` as SCSS / Less. Without a `lang`,
  scripts are JavaScript and styles are CSS. Svelte expressions such as
  `{count > 0}` and `{#if ready}` follow the script's language.
- **Astro.** Frontmatter and `<script>` are TypeScript, `<style>` is CSS, and
  expressions in the template are TSX.
- **Markdown.** A fence inside a `md` block is highlighted in the language it
  names, at any depth, and YAML or TOML frontmatter in its own.
- **Templates.** `erb` embeds Ruby, `ejs` embeds JavaScript, and `heex`
  embeds Elixir, each inside HTML.

```vue
<script setup lang="ts">
import { ref } from "vue";

const count = ref<number>(0);
</script>

<template>
  <button :disabled="count > 9" @click="count++">{{ count }}</button>
</template>

<style scoped lang="scss">
$brand: #ff0066;
button {
  color: $brand;
}
</style>
```

```nix
{
  programs.nix-secure-enclave-key = {
    enable = true;
    identities.git-signing.keyFile = "~/.ssh/id_enclave_key";
  };
}
```

```nu
let expensive = open usage.json
  | where cost > 10
  | get project
  | uniq
```

```fish
function fish_prompt
  set -l branch (git branch --show-current)
  echo "$branch" | string upper
end
```

```cmake
cmake_minimum_required(VERSION 3.28)
project(App)
add_executable(app main.cpp)
```

```vimscript
function! s:Run(cmd) abort
  let l:output = execute(a:cmd)
  echo "done"
endfunction
```

Unknown tags stay ordinary `<pre><code>` — for example `llvm`, `clojure`,
`ocaml`, `julia`, and `brainfuck`. Do not alias those onto an unrelated
grammar. Plain tags such as `text` and `gitignore` are escaped but not
tokenized.

```ts
import { oxContent } from "@ox-content/vite-plugin";

export default {
  plugins: [
    oxContent({
      highlight: true,
    }),
  ],
};
```

Token colors are `--octc-syntax-*` CSS custom properties on
`<pre class="ox-highlight css-variables">`, and `@ox-content/theme-color-*` packages resolve those variables. Without a
color scheme the properties fall back to GitHub Dark. After highlighting, code
block metadata (annotations, line numbers) is merged back into the native
output.

A `diff` fence paints added and removed lines with
`--octc-syntax-token-inserted` and `--octc-syntax-token-deleted`. A color
scheme that defines neither keeps its string and keyword colors for them.

Every `@ox-content/theme-color-*` scheme keeps each syntax color at WCAG AA
(4.5:1) against the code surface and against that surface under every line
annotation — highlight, focus, warning, error and diff. Where an upstream
palette falls short, the scheme keeps the hue and moves the lightness.

A few custom properties tune how a block is set:

| Property                     | Default                  | Effect                                                     |
| ---------------------------- | ------------------------ | ---------------------------------------------------------- |
| `--octc-code-tab-size`       | `4`                      | Columns a tab character occupies.                          |
| `--octc-code-pad-inline`     | `1.15rem`                | Inline padding between frame and code.                     |
| `--octc-code-pad-block`      | `1.1rem`                 | Block padding between frame and code.                      |
| `--octc-code-pad-inline-end` | `--octc-code-pad-inline` | Inline padding on the far side. The copy button widens it. |

Code is always laid out left to right, on right-to-left pages too. With
[`ssg.a11y`](./a11y.md) enabled, a printed page wraps long lines instead of
cutting them off at the margin and keeps each block's background.

### Optional Highlights backend

Select [Pierre Highlights](https://diffs.com/highlights) instead of the native
Tree-sitter engine:

```ts
oxContent({
  highlight: { engine: "highlights" },
});
```

The JavaScript/Vite pipeline loads `@pierre/highlights` and its bundled WebAssembly
lexers only when selected. Both engines use the existing theme-color variables,
inline highlighting, line numbers, annotations and anchors. `highlight: true`
continues to select Tree-sitter; `highlight: false` disables highlighting.
Highlights uses its bundled lexers first and falls back to Tree-sitter for additional
languages such as `nu`. Plain-text fences use the same themed wrapper as Tree-sitter.
A tag unknown to both engines stays plain. Token boundaries and syntax categories can differ between engines;
this option does not promise identical colors or faster full-site builds.

## Code Annotations

Annotations are opt-in so ordinary fences stay literal unless a site chooses an
annotation syntax:

```ts
oxContent({
  highlight: true,
  codeAnnotations: {
    // "attribute" (default) | "vitepress" | "both"
    notation: "both",
    // Attribute name used by the attribute syntax. Default: "annotate".
    metaKey: "annotate",
    // Render line numbers for every block. Default: false.
    defaultLineNumbers: false,
  },
});
```

Supported annotation kinds are `highlight`, `warning`, and `error`.

### Attribute notation

The default notation is a single fence attribute with `kind:lines` groups
separated by `;`. Line selectors accept single lines (`5`) and ranges (`3-4`):

````md
```ts annotate="highlight:1,6;warning:2;error:3"
export function loadUser(input: string) {
  if (!input) console.warn("missing payload");
  throw new Error("missing id");
}

const user = loadUser(payload);
console.log(user);
```
````

Rendered:

```ts annotate="highlight:1,6;warning:2;error:3"
export function loadUser(input: string) {
  if (!input) console.warn("missing payload");
  throw new Error("missing id");
}

const user = loadUser(payload);
console.log(user);
```

### VitePress notation

`notation: "vitepress"` (or `"both"`) enables VitePress-compatible fence
metadata and inline comment directives. The fence meta pieces compose
independently:

- `{1,3}` — highlighted lines.
- `[config.ts]` — a filename label rendered above the block.
- `:line-numbers` / `:line-numbers=7` / `:no-line-numbers` — line numbers per
  block, with an optional start.

````md
```ts:line-numbers=7 {1,3} [config.ts]
const token = readToken();
const expires = readExpiry(token);
refreshBefore(expires);
```
````

Rendered:

```ts:line-numbers=7 {1,3} [config.ts]
const token = readToken();
const expires = readExpiry(token);
refreshBefore(expires);
```

Inline comment directives annotate the line they sit on and are removed from
the output. This block is authored with `// [!code warning]` on the second
line and `// [!code error]` on the third:

```ts
const token = readToken();
console.warn("Token expires soon"); // [!code warning]
throw new Error("Token is invalid"); // [!code error]
```

Diff notation uses `// [!code --]` for removed and `// [!code ++]` for added
lines — this block carries them on the two `return` lines:

```ts
export function resolve(id: string) {
  return legacyResolve(id); // [!code --]
  return nativeResolve(id); // [!code ++]
}
```

`// [!code focus]` (or `// [!code focus:3]` for a range) dims everything but
the focused lines.

### Dense blocks

Dense API pages can opt a block into stable line fragments and wrapping
without custom components:

````md
```ts:line-numbers=27 :line-links=auth-loader :wrap [src/auth/load-user.ts]
export async function loadUserSession(request: Request) {
  const token = request.headers.get("authorization") ?? request.headers.get("x-legacy-auth-token");
  return fetchSession(token);
}
```
````

Rendered:

```ts:line-numbers=27 :line-links=auth-loader :wrap [src/auth/load-user.ts]
export async function loadUserSession(request: Request) {
  const token = request.headers.get("authorization") ?? request.headers.get("x-legacy-auth-token");
  return fetchSession(token);
}
```

`:line-links` adds `id` targets to rendered lines. With an explicit prefix,
line 27 above can be linked as `#auth-loader-L27`; without one, the prefix is
derived from the filename caption when present. `:wrap` wraps long lines inside
the code frame for mobile-heavy docs, while `:no-wrap` keeps the default
horizontal scrolling.

When `ssg.readerChrome.copy` is enabled, blocks whose VitePress inline
directives changed the visible code expose the original fence source to the
copy button. Plain and purely metadata-decorated blocks still copy their
visible code text.

Inline directives are consumed wherever they appear inside a code block —
including fence examples nested in an outer fence — so use the escape
directive below when a line needs to show annotation-looking text.

### Escaping

A standalone `// [!code escape]` comment is removed from the output and makes
the next line render literally. This block is authored with an escape comment
above the first `console.warn` line, so its `// [!code warning]` survives as
text while the second one becomes an annotation:

```ts
// [!code escape]
console.warn("literal"); // [!code warning]
console.warn("annotated"); // [!code warning]
```

### Custom meta key

Swap `annotate` for a more domain-specific attribute name:

```ts
oxContent({
  codeAnnotations: {
    metaKey: "markers",
  },
});
```

````md
```ts markers="highlight:2;warning:3"
const token = readToken();
refreshToken(token);
console.warn("Token expires soon");
```
````

## Code Imports

Import checked source files into Markdown instead of copy-pasting them:

```ts
oxContent({
  codeImports: {
    // Root for `@/` imports. Defaults to the Vite project root.
    rootDir: process.cwd(),
  },
});
```

The fence language is inferred from the file extension, and imported snippets
go through the same highlighting and annotation pipeline as inline fences.

Writing `<<< @/snippets/greet.ts` on its own line imports the whole file:

<<< @/snippets/greet.ts

A `{1-4}` suffix — `<<< @/snippets/greet.ts{1-4}` — imports a line range:

<<< @/snippets/greet.ts{1-4}

A named suffix — `<<< @/snippets/greet.ts{greet}` — imports the region
delimited by `#region greet` / `#endregion greet` comments, with the markers
themselves stripped:

<<< @/snippets/greet.ts{greet}

Because imports resolve at transform time, editing the source file updates
every page that imports it, and stale docs snippets stop being possible.

`<<<` references are resolved inside fenced code blocks too, so quote the
syntax with inline code (as this page does) when you need to show it
literally.

## Code Groups

For adjacent JS/TS/shell alternatives, opt in to `codeGroups` and wrap the
fences in `::: code-group` instead of hand-writing `<tabs>`. Titles come
from ` ```ts [label] ` or fence meta. See [Code Groups](./code-groups.md).

## Related

- [Code Groups](./code-groups.md) — VitePress-style grouped fences.
- [Quality Checks](./quality-checks.md) — lint, type-check, and test the code
  blocks themselves.
- [Typed Hover](./typed-hover.md) — build-time TypeScript hover overlays on
  `twoslash` fences.
- [Code Annotations example](../examples/code-annotations.md)
- [Code Imports example](../examples/code-imports.md)
