// Compare two wasm-bindgen --target nodejs builds, including string transfer.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const require = createRequire(import.meta.url);
const [base, head] = process.argv.slice(2).map((path) => require(resolve(path)));
const median = (xs) => xs.sort((a, b) => a - b)[Math.floor(xs.length / 2)];
for (const repeats of [1, 512]) {
  const md = "# 文書\n\nHello **world**.\n\n".repeat(repeats);
  const source = "---\ntitle: Test\n---\n" + md;
  const transform = (api) => api.transform(source, new api.WasmParserOptions());
  assert.deepEqual(transform(head), transform(base));
  assert.deepEqual(head.parseAndRender(md), base.parseAndRender(md));
  assert.equal(head.renderHtml(md), base.parseAndRender(md).html);
  for (const [name, before, after] of [
    ["transform", () => transform(base), () => transform(head)],
    ["HTML only", () => base.parseAndRender(md).html, () => head.renderHtml(md)],
  ]) {
    const samples = [[], []];
    for (let round = 0; round < 10; round++) {
      for (const i of round % 2 ? [1, 0] : [0, 1]) {
        const run = i ? after : before;
        const n = repeats === 1 ? 5000 : 30;
        const start = performance.now();
        for (let j = 0; j < n; j++) run();
        if (round) samples[i].push(((performance.now() - start) * 1000) / n);
      }
    }
    console.log(name, repeats, "blocks, median µs/call", samples.map(median));
  }
}
