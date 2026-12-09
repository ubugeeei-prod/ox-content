import assert from "node:assert/strict";
import fs from "node:fs";
import crypto from "node:crypto";
import os from "node:os";
import { createRequire } from "node:module";
import { performance } from "node:perf_hooks";
import path from "node:path";
const [baseDirectory, baseVersion, headDirectory, headVersion, outputFile] = process.argv.slice(2);
if (!outputFile)
  throw new Error(
    "Usage: node published.mjs BASE_DIR BASE_VERSION HEAD_DIR HEAD_VERSION OUTPUT_JSON",
  );
const before = createRequire(path.resolve(baseDirectory, "package.json"))("@ox-content/napi");
const after = createRequire(path.resolve(headDirectory, "package.json"))("@ox-content/napi");
assert.equal(before.version(), baseVersion);
assert.equal(after.version(), headVersion);
const sha = (value) =>
  crypto
    .createHash("sha256")
    .update(typeof value === "string" ? value : JSON.stringify(value))
    .digest("hex");
const median = (values) => [...values].sort((a, b) => a - b)[Math.floor(values.length / 2)];
async function measure(operation) {
  await operation();
  let count = 0;
  const start = performance.now();
  do {
    await operation();
    count++;
  } while (performance.now() - start < 200);
  const ns = ((performance.now() - start) * 1e6) / count;
  assert.ok(Number.isFinite(ns) && ns > 0);
  return ns;
}
async function paired(operations) {
  const samples = { before: [], after: [] };
  for (let round = 0; round < 7; round++)
    for (const variant of round % 2 ? ["after", "before"] : ["before", "after"])
      samples[variant].push(await measure(operations[variant]));
  return {
    samplesNanoseconds: samples,
    baseNs: median(samples.before),
    headNs: median(samples.after),
    speedup: median(samples.before) / median(samples.after),
  };
}
const rows = [];
for (const count of [1000, 10000]) {
  const docs = Array.from({ length: count }, (_, i) => ({
    id: `${i % 4 === 0 ? "guide" : "api"}/${i}`,
    title: `Reference ${i % 11}`,
    url: `/${i}`,
    body: `Configuration pipeline markdown rendering ${"render ".repeat(i % 7)}rareword${String(i).padStart(5, "0")}`,
    headings: ["Configuration"],
    code: [],
  }));
  const index = before.buildSearchIndex(docs);
  assert.deepEqual(JSON.parse(after.buildSearchIndex(docs)), JSON.parse(index));
  rows.push({
    surface: "published NAPI buildSearchIndex, input conversion and JSON serialization included",
    documents: count,
    inputSha256: sha(docs),
    outputsIdentical: true,
    ...(await paired({
      before: () => before.buildSearchIndex(docs),
      after: () => after.buildSearchIndex(docs),
    })),
  });
  for (const query of [
    "configuration",
    "configuration pipeline",
    "@guide configuration",
    '"configuration pipeline"',
    "rareword00001",
  ]) {
    const options = { fuzzy: false, prefix: false, limit: 10 };
    const expected = before.searchIndex(index, query, options);
    assert.ok(expected.length > 0);
    assert.deepEqual(after.searchIndex(index, query, options), expected);
    const operation = (api) => () => {
      const result = api.searchIndex(index, query, options);
      assert.equal(result.length, expected.length);
    };
    rows.push({
      surface: "published NAPI searchIndex, JSON deserialization and output conversion included",
      documents: count,
      query,
      limit: 10,
      options,
      indexBytes: Buffer.byteLength(index),
      indexSha256: sha(index),
      resultSha256: sha(expected),
      outputsIdentical: true,
      ...(await paired({ before: operation(before), after: operation(after) })),
    });
  }
}
const words = Array.from(
  { length: 10000 },
  (_, i) => `configurecomponent${String(i).padStart(5, "0")}`,
);
const docs = Array.from({ length: 100 }, (_, i) => ({
  id: String(i),
  title: "Reference",
  url: `/${i}`,
  body: words.slice(i * 100, (i + 1) * 100).join(" "),
  headings: [],
  code: [],
}));
const indexJson = before.buildSearchIndex(docs),
  index = JSON.parse(indexJson);
function generated(api) {
  let source = api.generateSearchModule(
    JSON.stringify({
      enabled: true,
      limit: 10,
      prefix: false,
      fuzzy: true,
      placeholder: "Search",
      hotkey: "/",
    }),
    "/index.json",
  );
  const sourceSha256 = sha(source);
  source = source
    .replace(/^export \{[^\n]+\};?$/gm, "")
    .replace(/export default \{[\s\S]*?\};?/g, "")
    .replace(/^export (?=(?:async )?function|const|let)/gm, "");
  let loads = 0;
  const runtime = Function(
    "fetch",
    source + "\nreturn {search};",
  )(async () => {
    loads++;
    return { json: async () => index };
  });
  return { runtime, sourceSha256, loads: () => loads };
}
const runtimes = { before: generated(before), after: generated(after) };
const queries = ["configurecomponent0012", "configurecomponent00012x"];
const execute = async (runtime) => {
  const result = [];
  for (const query of queries)
    result.push(await runtime.search(query, { fuzzy: true, prefix: false, limit: 10 }));
  return result;
};
const expected = await execute(runtimes.before.runtime);
assert.deepEqual(await execute(runtimes.after.runtime), expected);
rows.push({
  surface: "JavaScript module generated by published NAPI, loaded index, no network",
  terms: 10000,
  queries,
  documents: 100,
  indexSha256: sha(indexJson),
  sourceSha256: { before: runtimes.before.sourceSha256, after: runtimes.after.sourceSha256 },
  resultSha256: sha(expected),
  outputsIdentical: true,
  ...(await paired({
    before: () => execute(runtimes.before.runtime),
    after: () => execute(runtimes.after.runtime),
  })),
});
assert.equal(runtimes.before.loads(), 1);
assert.equal(runtimes.after.loads(), 1);
const result = {
  before: baseVersion,
  after: headVersion,
  driverSha256: sha(fs.readFileSync(new URL(import.meta.url), "utf8")),
  rounds: 7,
  millisPerSample: 200,
  environment: {
    recordedAt: new Date().toISOString(),
    node: process.version,
    arch: process.arch,
    platform: process.platform,
    os: os.release(),
    cpu: os.cpus()[0].model,
  },
  rows,
};
fs.writeFileSync(path.resolve(outputFile), JSON.stringify(result, null, 2) + "\n");
console.log(JSON.stringify(result));
