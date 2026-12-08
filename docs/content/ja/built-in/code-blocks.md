---
title: コードブロック
description: フェンス付きコードブロック向けのシンタックスハイライト、コード注釈、コードインポートです。
---

# コードブロック

3 つのオプトイン機能がフェンス付きコードブロックを拡張します。tree-sitter シンタックス
ハイライト、ハイライトと diff マーカー向けの注釈構文、
本物のソースファイルからのスニペットインポートです。このサイトは 3 つとも有効にしているので、
下の例はすべてライブ描画です。

サンプルのオンデマンド **Run** / **Typecheck** は別パッケージ
[`@ox-content/code-play`](../packages/code-play.md) です。
`@ox-content/vite-plugin` の一部ではありません。[Code Play の例](/examples/code-play.md) を見てください。

| オプション        | 型                                   | 既定    |
| ----------------- | ------------------------------------ | ------- |
| `highlight`       | `boolean` / `HighlightOptions`       | `false` |
| `codeAnnotations` | `boolean` / `CodeAnnotationsOptions` | `false` |
| `codeImports`     | `boolean` / `CodeImportOptions`      | `false` |
| `codeGroups`      | `boolean` / `CodeGroupOptions`       | `false` |

## シンタックスハイライト

ハイライトはオプトインです。有効にすると、フェンス付きブロックと言語タグ付きインライン
コードはネイティブ tree-sitter エンジンを通ります。ネイティブ文法がない言語は
普通の `<pre><code>` のままです。ハイライトされません。
専用の文法を同梱していない近い形式は、既存文法でソース文字列を安全に保てる場合だけ
best-effort alias として扱います。`jsonc` / `json5` / `webmanifest` は JSON、
`vue` / `angular` / `mdx` は HTML、`flow` / `javascriptreact` は
JavaScript、`typescriptreact` は TSX を使います。`text`、`gitignore`、
`dockerignore`、`conf` のように構文と呼べるものがないタグは、エスケープ済みの
plain text として描画します。

### 対応言語

下のフェンスタグはネイティブ文法でトークン化します。同じセルの alias は同じ文法です。

| 言語             | フェンスタグ                                                       |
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

### 埋め込み言語

複数の言語を含むブロックは、それぞれの言語でハイライトします。

- **単一ファイルコンポーネント。** `vue` / `html` / `svelte` フェンスでは、
  `<script lang="ts">` を TypeScript（`lang="tsx"` は TSX）、
  `<style lang="scss">` / `lang="less"` を SCSS / Less としてハイライトします。
  `lang` がなければ script は JavaScript、style は CSS です。Svelte の
  `{count > 0}` や `{#if ready}` などの式は script の言語に従います。
- **Astro。** frontmatter と `<script>` は TypeScript、`<style>` は CSS、
  テンプレート内の式は TSX です。
- **Markdown。** `md` ブロックの中のフェンスは、何段入れ子でも名指しされた言語で
  ハイライトします。YAML / TOML frontmatter もそれぞれの言語で扱います。
- **テンプレート。** `erb` は Ruby、`ejs` は JavaScript、`heex` は Elixir を、
  それぞれ HTML の中に埋め込みます。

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

未知のタグは普通の `<pre><code>` のままです。例: `llvm`、`clojure`、
`ocaml`、`julia`、`brainfuck`。無関係な文法へ alias しません。`text` や
`gitignore` などの plain タグはエスケープのみで、トークン化しません。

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

トークン色は `<pre class="ox-highlight css-variables">` 上の
`--octc-syntax-*` CSS カスタムプロパティです。ハイライトは
両エンジンで`@ox-content/theme-color-*` パッケージが
これらの変数を解決します。カラースキームがなければプロパティは GitHub
Dark にフォールバックします。ハイライトのあと、コードブロックメタデータ（注釈、行番号）は
ネイティブ出力へ戻しマージされます。

`diff` フェンスは、追加行と削除行を `--octc-syntax-token-inserted` と
`--octc-syntax-token-deleted` で塗ります。どちらも定義していないカラースキームでは、
文字列色とキーワード色がそのまま使われます。

すべての `@ox-content/theme-color-*` スキームは、各 syntax color をコード面に対して、
さらにハイライト・フォーカス・警告・エラー・diff の各行注釈を重ねた面に対しても
WCAG AA（4.5:1）に保ちます。元のパレットがそれに届かない色は、色相を保ったまま
明度だけを動かします。

ブロックの組み方は次のカスタムプロパティで調整できます。

| プロパティ                   | 既定値                   | 効果                                                               |
| ---------------------------- | ------------------------ | ------------------------------------------------------------------ |
| `--octc-code-tab-size`       | `4`                      | タブ文字が占める桁数。                                             |
| `--octc-code-pad-inline`     | `1.15rem`                | 枠とコードの間のインライン方向の余白。                             |
| `--octc-code-pad-block`      | `1.1rem`                 | 枠とコードの間のブロック方向の余白。                               |
| `--octc-code-pad-inline-end` | `--octc-code-pad-inline` | 反対側のインライン方向の余白。コピーボタンがある場合は広がります。 |

コードは右から左へ書くページでも常に左から右へ組まれます。
[`ssg.a11y`](./a11y.md) を有効にすると、印刷時に長い行を余白で切らずに折り返し、
ブロックの背景色も保ちます。

### Highlightsエンジンの選択

ネイティブのTree-sitterの代わりに、[Pierre Highlights](https://diffs.com/highlights)を選べます。

```ts
oxContent({
  highlight: { engine: "highlights" },
});
```

JavaScript/Viteの処理経路では、選択時だけ`@pierre/highlights`とWasm字句解析器を読み込みます。
既存のテーマ用CSS変数、インラインコード、行番号、注釈、行アンカーに対応します。
`highlight: true`は引き続きTree-sitterを選び、`highlight: false`は無効化します。
Highlights が対応していない `nu` などの言語は Tree-sitter で処理します。
プレーンテキストには Tree-sitter と同じテーマを適用します。両方のエンジンで未対応の言語はそのまま表示します。
字句の区切りと分類が異なるため、完全な配色一致やサイト全体の高速化を保証するものではありません。

## コード注釈

注釈はオプトインなので、サイトが注釈構文を選ばない限り、普通のフェンスはリテラルのままです。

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

対応する注釈の種類は `highlight`、`warning`、`error` です。

### 属性記法

既定の記法は、`;` で区切った `kind:lines` グループを持つ単一のフェンス属性です。
行セレクターは単一行（`5`）と範囲（`3-4`）を受け付けます。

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

描画結果:

```ts annotate="highlight:1,6;warning:2;error:3"
export function loadUser(input: string) {
  if (!input) console.warn("missing payload");
  throw new Error("missing id");
}

const user = loadUser(payload);
console.log(user);
```

### VitePress 記法

`notation: "vitepress"`（または `"both"`）は、互換のフェンス
メタデータとインラインコメントディレクティブを有効にします。フェンス meta の部品は独立して合成されます。

- `{1,3}` — ハイライト行。
- `[config.ts]` — ブロックの上に描画されるファイル名ラベル。
- `:line-numbers` / `:line-numbers=7` / `:no-line-numbers` — ブロックごとの行番号。
  任意の開始付き。

````md
```ts:line-numbers=7 {1,3} [config.ts]
const token = readToken();
const expires = readExpiry(token);
refreshBefore(expires);
```
````

描画結果:

```ts:line-numbers=7 {1,3} [config.ts]
const token = readToken();
const expires = readExpiry(token);
refreshBefore(expires);
```

インラインコメントディレクティブは乗っている行に注釈を付け、出力から取り除かれます。
このブロックは 2 行目に `// [!code warning]`、3 行目に `// [!code error]` で書いています。

```ts
const token = readToken();
console.warn("Token expires soon"); // [!code warning]
throw new Error("Token is invalid"); // [!code error]
```

diff 記法は削除に `// [!code --]`、追加に `// [!code ++]` を使います。
このブロックは 2 つの `return` 行に付けています。

```ts
export function resolve(id: string) {
  return legacyResolve(id); // [!code --]
  return nativeResolve(id); // [!code ++]
}
```

`// [!code focus]`（範囲なら `// [!code focus:3]`）は、フォーカスした行以外を暗くします。

インラインディレクティブは、コードブロック内のどこに現れても消費されます。
外側のフェンスに入れ子になったフェンス例も含みます。注釈に見えるテキストを行に出す必要があるときは、
下のエスケープディレクティブを使ってください。

### エスケープ

単独の `// [!code escape]` コメントは出力から取り除かれ、
次の行をリテラルに描画します。このブロックは最初の `console.warn` 行の上にエスケープコメントを書いているので、
その `// [!code warning]` はテキストとして残り、2 つ目は注釈になります。

```ts
// [!code escape]
console.warn("literal"); // [!code warning]
console.warn("annotated"); // [!code warning]
```

### カスタム meta キー

`annotate` をよりドメイン固有の属性名へ差し替えます。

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

## コードインポート

コピー＆ペーストせず、検査済みソースファイルを Markdown へインポートします。

```ts
oxContent({
  codeImports: {
    // Root for `@/` imports. Defaults to the Vite project root.
    rootDir: process.cwd(),
  },
});
```

フェンス言語はファイル拡張子から推測され、インポートしたスニペットは
インラインフェンスと同じハイライトと注釈パイプラインを通ります。

単独行に `<<< @/snippets/greet.ts` と書くと、ファイル全体をインポートします。

<<< @/snippets/greet.ts

`{1-4}` 接尾辞 — `<<< @/snippets/greet.ts{1-4}` — は行範囲をインポートします。

<<< @/snippets/greet.ts{1-4}

名前付き接尾辞 — `<<< @/snippets/greet.ts{greet}` — は
`#region greet` / `#endregion greet` コメントで区切られた領域をインポートし、マーカー
自身は取り除きます。

<<< @/snippets/greet.ts{greet}

インポートは transform 時に解決されるので、ソースファイルを編集すると
インポートしているすべてのページが更新され、古い docs スニペットは起きにくくなります。

`<<<` 参照はフェンス付きコードブロックの中でも解決されるので、リテラルに見せたいときは
（このページのように）インラインコードで構文を引用してください。

## コードグループ

隣り合う JS / TS / shell の別例は、`codeGroups` をオンにしてフェンスを `::: code-group` で囲みます。手書きの `<tabs>` は不要です。タイトルは ` ```ts [label] ` かフェンス meta です。[コードグループ](./code-groups.md) を見てください。

## 関連

- [コードグループ](./code-groups.md) — VitePress 風のグループ化フェンス。
- [品質チェック](./quality-checks.md) — コードブロック自体を lint、型チェック、テストする。
- [型ホバー](./typed-hover.md) — `twoslash` フェンスのビルド時 TypeScript 型オーバーレイ。
- [コード注釈の例](/examples/code-annotations.md)
- [コードインポートの例](/examples/code-imports.md)
