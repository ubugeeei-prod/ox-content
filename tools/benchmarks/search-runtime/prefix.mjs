// Run with paths to the previous and current checkouts.
import assert from "node:assert/strict";
import { loadRuntime } from "./load.mjs";

const roots = process.argv.slice(2);
assert.equal(roots.length, 2, "prefix.mjs BASE HEAD");
const index = {};
const df = {};
const documents = [];
for (let id = 0; id < 1000; id++) {
  const words = [];
  for (let i = 0; i < 30; i++) {
    const term = id.toString(36).padStart(2, "0") + "method" + i;
    words.push(term);
    index[term] = [{ doc_idx: id, tf: 1, field: "Body" }];
    df[term] = 1;
  }
  documents.push({
    id: String(id),
    url: "/" + id,
    title: "API",
    headings: [],
    code: [],
    body: words.join(" "),
  });
}
const data = JSON.stringify({ documents, index, df, doc_count: documents.length, avg_dl: 30 });
const queries = ["1am", "1ame", "1ameth", "1amethod2"];
async function type(runtime) {
  const results = [];
  for (const query of queries)
    results.push(await runtime.search(query, { prefix: true, fuzzy: false }));
  return results;
}
for (const variant of ["rust", "vite"]) {
  const runtimes = roots.map((root) => loadRuntime(root, variant, JSON.parse(data)));
  const expected = await type(runtimes[0]);
  assert(expected.every((row) => row.length > 0));
  assert.deepEqual(await type(runtimes[1]), expected);
  for (const cold of [true, false]) {
    const samples = [[], []];
    for (let round = 0; round < 9; round++) {
      for (const i of round % 2 ? [0, 1] : [1, 0]) {
        const start = performance.now();
        await type(cold ? loadRuntime(roots[i], variant, JSON.parse(data)) : runtimes[i]);
        samples[i].push(performance.now() - start);
      }
    }
    console.log(
      variant,
      cold ? "load + 4 queries" : "4 queries",
      "ms",
      samples.map((xs) => xs.sort((a, b) => a - b)[4]),
    );
  }
}
