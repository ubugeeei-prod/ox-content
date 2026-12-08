import assert from "node:assert/strict";
import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { execFileSync } from "node:child_process";
import { performance } from "node:perf_hooks";
import { loadRuntime } from "./load.mjs";

const [base, head, output = ".perf/browser-search-results"] = process.argv
  .slice(2)
  .map((p) => path.resolve(p));
assert.ok(base && head, "compare.mjs BASE HEAD [OUTPUT]");
const rounds = Number(process.env.OX_CONTENT_PERF_ROUNDS || 7);
const millis = Number(process.env.OX_CONTENT_PERF_MILLIS || 100);
assert.ok(Number.isInteger(rounds) && rounds > 0 && rounds <= 99);
fs.mkdirSync(output, { recursive: true });
function markdown(dir, files = []) {
  if (!fs.existsSync(dir)) return files;
  for (const item of fs
    .readdirSync(dir, { withFileTypes: true })
    .sort((a, b) => a.name.localeCompare(b.name))) {
    if (item.name === ".git") continue;
    const file = path.join(dir, item.name);
    if (item.isDirectory()) markdown(file, files);
    else if (item.name.endsWith(".md")) files.push(file);
  }
  return files;
}
function indexFor(documents) {
  const index = Object.create(null),
    df = Object.create(null);
  let total = 0;
  for (let doc_idx = 0; doc_idx < documents.length; doc_idx++) {
    const terms = documents[doc_idx].body.toLowerCase().match(/[\p{L}\p{N}_]{3,}/gu) || [];
    total += terms.length;
    const counts = new Map();
    for (const term of terms) counts.set(term, (counts.get(term) || 0) + 1);
    for (const [term, tf] of counts) {
      (index[term] ||= []).push({ doc_idx, tf, field: "Body" });
      df[term] = (df[term] || 0) + 1;
    }
  }
  return {
    documents,
    index,
    df,
    doc_count: documents.length,
    avg_dl: total / Math.max(1, documents.length),
  };
}
const documents = markdown(path.join(head, "docs/content"))
  .concat(markdown(path.join(head, "tools/benchmarks/corpus")))
  .map((file, i) => ({
    id: String(i),
    url: `/${i}`,
    title: path.basename(file),
    body: fs.readFileSync(file, "utf8"),
    headings: [],
    code: [],
  }));
const identifiers = Array.from({ length: 100 }, (_, i) => ({
  id: String(i),
  url: `/${i}`,
  title: "Reference",
  body: Array.from(
    { length: 100 },
    (_, j) => `configurecomponent${String(i * 100 + j).padStart(5, "0")}`,
  ).join(" "),
  headings: [],
  code: [],
}));
const fixtures = [
  ["identifiers", indexFor(identifiers), ["configurecomponent0012", "configurecomponent00012x"]],
  ["documentation", indexFor(documents), ["instal", "componnet", "configuratoin", "réactivité"]],
];
const median = (values) => [...values].sort((a, b) => a - b)[Math.floor(values.length / 2)];
async function measure(operation) {
  await operation();
  const start = performance.now();
  let count = 0;
  do {
    await operation();
    count++;
  } while (performance.now() - start < millis);
  return ((performance.now() - start) * 1e6) / count;
}
const rows = [];
for (const variant of ["rust", "vite"])
  for (const [fixture, index, queries] of fixtures) {
    const runtimes = {
      base: loadRuntime(base, variant, index),
      head: loadRuntime(head, variant, index),
    };
    const terms = Object.keys(index.index);
    const weights = (runtime) =>
      queries.map((query) => terms.map((term) => runtime.fuzzyWeight(query, term)));
    assert.deepEqual(
      weights(runtimes.base),
      weights(runtimes.head),
      `${variant}/${fixture} weights`,
    );
    const execute = async (runtime) => {
      const results = [];
      for (const query of queries)
        results.push(await runtime.search(query, { fuzzy: true, prefix: false, limit: 10 }));
      return results;
    };
    const before = JSON.stringify(await execute(runtimes.base));
    const after = JSON.stringify(await execute(runtimes.head));
    assert.equal(after, before, `${variant}/${fixture} complete results`);
    fs.writeFileSync(path.join(output, `${variant}-${fixture}-results.json`), after + "\n");
    for (const mode of ["distance", "search"]) {
      const samples = { base: [], head: [] };
      for (let round = 0; round < rounds; round++)
        for (const revision of round % 2 ? ["head", "base"] : ["base", "head"]) {
          const runtime = runtimes[revision];
          samples[revision].push(
            await measure(
              mode === "distance"
                ? () => {
                    let sum = 0;
                    for (const query of queries)
                      for (const term of terms) sum += runtime.fuzzyWeight(query, term);
                    return sum;
                  }
                : () => execute(runtime),
            ),
          );
        }
      rows.push({
        variant,
        fixture,
        mode,
        terms: terms.length,
        documents: index.documents.length,
        queries: queries.length,
        rounds,
        samplesNanoseconds: samples,
        baseNs: median(samples.base),
        headNs: median(samples.head),
        speedup: median(samples.base) / median(samples.head),
        outputsIdentical: true,
        outputSha256: crypto.createHash("sha256").update(after).digest("hex"),
      });
    }
  }
const sha = (root) =>
  execFileSync("git", ["-C", root, "rev-parse", "HEAD"], { encoding: "utf8" }).trim();
const report = {
  base: sha(base),
  head: sha(head),
  dirty: Object.fromEntries(
    [
      ["base", base],
      ["head", head],
    ].map(([name, root]) => [
      name,
      Boolean(
        execFileSync("git", ["-C", root, "status", "--porcelain", "--untracked-files=no"], {
          encoding: "utf8",
        }).trim(),
      ),
    ]),
  ),
  runtimeSourceSha256: Object.fromEntries(
    [
      ["base", base],
      ["head", head],
    ].map(([name, root]) => [
      name,
      Object.fromEntries(
        [
          "crates/ox_content_search/src/search-runtime.js",
          "crates/ox_content_search/src/fuzzy-runtime.js",
          "npm/vite-plugin-ox-content/src/search/local-runtime.ts",
          "npm/vite-plugin-ox-content/src/search/local-runtime-fuzzy.ts",
        ].map((file) => [
          file,
          fs.existsSync(path.join(root, file))
            ? crypto
                .createHash("sha256")
                .update(fs.readFileSync(path.join(root, file)))
                .digest("hex")
            : null,
        ]),
      ),
    ]),
  ),
  measuredAt: new Date().toISOString(),
  prHead: process.env.PR_HEAD_SHA ?? null,
  environment: {
    node: process.version,
    platform: process.platform,
    arch: process.arch,
    cpu: os.cpus()[0].model,
  },
  scope:
    "Loaded browser runtimes; complete query includes tokenization, scoring, sorting and snippets. Index construction/loading are excluded.",
  rows,
};
fs.writeFileSync(path.join(output, "report.json"), JSON.stringify(report, null, 2) + "\n");
console.log(
  "Full weights and complete serialized results are identical. Seven alternating rounds by default.\n",
);
console.log(
  "| Runtime | Fixture | Mode | Base ms | Head ms | Speedup |\n| --- | --- | --- | ---: | ---: | ---: |",
);
for (const row of rows)
  console.log(
    `| ${row.variant} | ${row.fixture} | ${row.mode} | ${(row.baseNs / 1e6).toFixed(3)} | ${(row.headNs / 1e6).toFixed(3)} | ${row.speedup.toFixed(2)}x |`,
  );
