import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vite-plus/test";
import { highlightCode } from "./highlight";
import { importNapiModuleSync } from "./napi";

const repoRoot = join(dirname(fileURLToPath(import.meta.url)), "../../..");

const block = (lang: string, code: string) =>
  `<pre><code class="language-${lang}">${code}</code></pre>`;

describe("highlightCode", () => {
  it("highlights a supported ts block with --octc-syntax-* token variables", async () => {
    const highlighted = await highlightCode(block("ts", "const value = 1;"));

    expect(highlighted).toContain("var(--octc-syntax-token-");
    expect(highlighted).toContain("var(--octc-syntax-token-keyword");
    expect(highlighted).toContain("var(--octc-syntax-token-constant");
    // No baked hex token colors — theme-color packages resolve the variables.
    expect(highlighted).not.toMatch(/color:\s*#[0-9a-f]{6}/i);
    // An identifier nothing more specific claims stays at the foreground
    // color, and the spaces around it join its span rather than getting one
    // of their own.
    expect(highlighted).toContain('var(--octc-syntax-foreground, #e6edf3)"> value </span>');
    expect(highlighted).not.toContain("> </span>");
  });

  it("leaves an unknown language unhighlighted", async () => {
    const highlighted = await highlightCode(block("brainfuck", "+[-]"));

    expect(highlighted).toContain("+[-]");
    expect(highlighted).not.toContain("--octc-syntax-token");
  });

  it("highlights vue through the native html-adjacent alias", async () => {
    const highlighted = await highlightCode(
      block("vue", "&lt;template&gt;&lt;p&gt;hi&lt;/p&gt;&lt;/template&gt;"),
    );

    expect(highlighted).toContain("template");
    expect(highlighted).toContain("hi");
    expect(highlighted).toContain("var(--octc-syntax-token-");
    expect(highlighted).toContain('data-language="vue"');
  });

  it("highlights standalone language-tagged code inline", async () => {
    const html =
      '<p><code class="ox-api-entry__signature ox-api-entry__signature--highlighted language-typescript">function capitalize(value: string): string</code></p>';

    const highlighted = await highlightCode(html);

    expect(highlighted).toContain("var(--octc-syntax-token-");
    expect(highlighted).toContain("ox-highlight-inline");
    expect(highlighted).toContain("function");
    expect(highlighted).toContain("capitalize");
  });

  it("keeps HTML special characters escaped", async () => {
    const highlighted = await highlightCode(block("ts", 'const s = "a &lt; b &amp; c &gt; d";'));

    expect(highlighted).toContain("&lt;");
    expect(highlighted).toContain("&amp;");
    expect(highlighted).toContain("&gt;");
    expect(highlighted).not.toContain("a < b");
  });

  it("highlights a single-file component in the languages it declares", async () => {
    const highlighted = await highlightCode(
      block(
        "vue",
        '&lt;script setup lang="ts"&gt;\nconst count = ref&lt;number&gt;(0);\n&lt;/script&gt;\n&lt;style lang="scss"&gt;\n$brand: #ff0066;\n&lt;/style&gt;',
      ),
    );

    // As JavaScript, `ref<number>(0)` is two comparisons and `<number>` is
    // never a type. As TypeScript the type argument is a built-in type.
    expect(highlighted).toMatch(/token-constant[^>]*>number</);
    // `$brand` is only a variable to an SCSS grammar.
    expect(highlighted).toMatch(/token-parameter[^>]*>\$brand</);
  });

  it("highlights a fence nested in a markdown block in the language it names", async () => {
    const highlighted = await highlightCode(
      block("md", "# Title\n\n```ts\nconst nested = true;\n```\n"),
    );

    // The first token of the nested block is the one the layers used to
    // fight over.
    expect(highlighted).toMatch(/token-keyword[^>]*>const</);
    expect(highlighted).toMatch(/token-constant[^>]*>true</);
  });

  it("paints a diff with its own tokens, falling back to string and keyword colors", async () => {
    const highlighted = await highlightCode(
      block("diff", "-const removed = 2;\n+const added = 3;\n"),
    );

    expect(highlighted).toContain(
      "var(--octc-syntax-token-inserted, var(--octc-syntax-token-string, #7ee787))",
    );
    expect(highlighted).toContain(
      "var(--octc-syntax-token-deleted, var(--octc-syntax-token-keyword, #ffa198))",
    );
  });

  it("documents every fence tag the native highlighter answers to", () => {
    // Tags that render as escaped plain text are described in prose, not in
    // the table of grammars.
    const plain = new Set([
      "text",
      "plaintext",
      "txt",
      "plain",
      "gitignore",
      "dockerignore",
      "yarnrc",
      "conf",
      "config",
    ]);
    const tags = importNapiModuleSync()
      .nativeHighlightLanguages()
      .filter((tag) => !plain.has(tag));
    expect(tags.length).toBeGreaterThan(150);

    for (const page of [
      "docs/content/built-in/code-blocks.md",
      "docs/content/ja/built-in/code-blocks.md",
    ]) {
      const source = readFileSync(join(repoRoot, page), "utf8");
      const missing = tags.filter((tag) => !source.includes(`\`${tag}\``));
      expect(missing, page).toEqual([]);
    }
  });
});
