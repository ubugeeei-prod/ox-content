---
title: Markdown ソースの併記
description: 生成 HTML の横に、元の Markdown をオプトインで書き出す。
---

# Markdown ソースの併記

`ssg.markdownSource` を有効にすると、SSG ビルドは公開した各 HTML ページの横に
元の Markdown を書き出します。`vite dev` でも同じ URL で配信します。
省略またはオフのときは何も足しません。

```ts
import { oxContent } from "@ox-content/vite-plugin";

export default {
  plugins: [
    oxContent({
      ssg: {
        markdownSource: true,
      },
    }),
  ],
};
```

`false` または省略は追加ファイルを書きません。`true` は既定で有効にします。
オブジェクトにすると機能をオンにし、alternate リンクだけオフにしたり、
既定テーマの Copy as Markdown をオプトインしたりできます。

```ts
oxContent({
  ssg: {
    markdownSource: {
      alternate: false,
      copy: true,
    },
  },
});
```

| オプション       | 型                                  | 既定    |
| ---------------- | ----------------------------------- | ------- |
| `markdownSource` | `boolean` / `MarkdownSourceOptions` | `false` |
| `alternate`      | `boolean`                           | `true`  |
| `accept`         | `boolean`                           | `false` |
| `copy`           | `boolean`                           | `false` |

## Accept による切り替え

`ssg: { markdownSource: { accept: true } }` で、Vite dev、Vite preview、
Fetch ルーターが HTML と同じ URL で公開 Markdown を返します。

```sh
curl -H 'Accept: text/markdown' http://localhost:5173/guide/
```

GET と HEAD で Markdown を明示し、品質値が正かつ HTML 以上の場合に切り替わります。
ワイルドカードだけなら HTML のままです。どちらにも `Vary: Accept` が付きます。
preview はビルド時の公開一覧 `ox-content-markdown.json` を使います。
静的ファイルだけを配信するホストでは、サーバーまたは CDN 側の設定が必要です。

## ページ編集を有効にする

各項目を独立して設定できます。従来の GitHub 編集リンクも残ります。

```ts
oxContent({
  editThisPage: { repoUrl: "https://github.com/org/site", rootDir: "content" },
  ssg: {
    wysiwyg: true,
    pullRequest: { endpoint: "/api/docs/pr" },
    markdownSource: { accept: true },
  },
});
```

`wysiwyg` で見出し、段落、箇条書き、引用、太字、斜体、インラインコードを
画面上で編集し、差分を確認して手元に保存できます。拡張記法は Markdown に
切り替えて編集します。`pullRequest` 単独ではソース編集画面になります。
どちらも併記設定にかかわらず、**frontmatter を含む原稿全文を公開 HTML に埋め込みます**。
非公開の情報が含まれないことを事前に確認してください。

下書き PR を作成する場合は、指定したパスに Node の Fetch ハンドラーを設置します。

```ts
import { createGitHubPullRequestHandler } from "@ox-content/vite-plugin/router";

export const POST = createGitHubPullRequestHandler({
  origin: "https://docs.example.com",
  repository: "org/site",
  branch: "main",
  files: new Map([["guide.md", "content/guide.md"]]),
  authenticate: async (request) => {
    const user = await getSignedInUser(request);
    return user ? { token: user.githubToken } : null;
  },
});
```

`getSignedInUser` はアプリのセッション管理に合わせて実装します。
ログイン本人のブランチ作成・コミット・PR 作成権限を使います。
同名の既存フォークを使う場合はセッションから `forkOwner` も返します。
トークンはサーバーだけで扱います。`files` には編集を許可するファイルだけを
`srcDir` からの相対パスとリポジトリ内のパスの組で登録します。
差分確認後に送信すると、ベースコミットの原稿と照合し、一致すれば別ブランチと
下書き PR を作ります。変更済みなら 409 で停止します。コミットや PR 作成の
途中で失敗した場合は新しいブランチが残ることがあります。

## URL の対応

併記ファイルはソースのファイルツリーではなく、**公開された**ページ URL に
従います。HTML の出力拡張子は変わりません。併記は常に `.md` です。

| 公開 HTML                                  | 併記                  |
| ------------------------------------------ | --------------------- |
| `/blog/slug/index.html`                    | `/blog/slug.md`       |
| `/index.html`                              | `/index.md`           |
| `/guide/index.htm`（独自拡張子）           | `/guide.md`           |
| `/docs/guide/index.html`（`base`）         | `/docs/guide.md`      |
| `/getting-started/index.html`（permalink） | `/getting-started.md` |
| `/ja/guide/index.html`（ロケール）         | `/ja/guide.md`        |

パス脱出（`..`）は拒否します。同じ併記に解決する 2 ページは先のページを残し、
後のページをスキップします。

## frontmatter

併記はソースファイルの **バイト列そのもの** で、YAML frontmatter も含みます。
取り除いたり書き換えたりしません。HTML から Markdown を復元すると執筆構文が
落ちます。この経路はページ変換ですでに読んだバイトをコピーし、併記のためだけに
Markdown を再パースしません。

## 下書きと除外

`draft: true` と `unlisted: true` のソースは、非公開ページの HTML が残る場合でも
書き出さず配信しません。[`publishState`](./drafts.md) がオンなら、予約公開と
期限切れもそのフィルタに従います。

著者ソースがない生成ページ（ブログ索引、タクソノミー、セクション索引、404）
には併記を付けません。

## alternate リンクとテーマ

`alternate` がオン（既定）のとき、生成 HTML には次が入ります。

```html
<link rel="alternate" type="text/markdown" href="/guide.md" />
```

独自レンダラとテーマは `usePageProps()` から同じ URL を読めます。

```tsx
const page = usePageProps();
return page.markdownSource ? <a href={page.markdownSource}>ソース</a> : null;
```

`copy` がオンのとき、既定テーマはタイトル付近に **Copy as Markdown** ボタンと
**View Markdown** リンクを付けます（「このページを編集」があるときはその隣）。
コピーは併記の `.md` URL を取得し、frontmatter を含む元のソースバイトを
クリップボードに書きます。View Markdown は静的な `<a href="…md">` なので
JavaScript なしでも開けます。併記がオンでも `copy` は明示しない限りオフです。

このリポジトリのドキュメントサイトは `markdownSource: { copy: true }` で
コントロールを有効にしています。

## 関連

- [SSG 出力プリミティブ](./ssg-output.md)
- [サイト生成](./site-generation.md)
- [下書き / 非公開 / 予約公開](./drafts.md)
- [パーマリンクと Cascade](./permalinks.md)
- [Sitemap / robots / llms.txt](./site-maps.md)
- [組み込み機能の一覧](../built-in-features.md)
