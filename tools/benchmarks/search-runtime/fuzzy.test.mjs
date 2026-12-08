import assert from "node:assert/strict";
import path from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";
import { loadRuntime } from "./load.mjs";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../..");
// Independent full-width oracle preserves the pre-optimization row cutoff,
// including its short-token final-cell behavior and UTF-16 code-unit semantics.
function oracle(a, b) {
  if (a.length < 3 || b.length < 3) return 0;
  const k = Math.max(a.length, b.length) >= 6 ? 2 : 1;
  if (Math.abs(a.length - b.length) > k) return 0;
  let previous = Array.from({ length: b.length + 1 }, (_, j) => j);
  for (let i = 1; i <= a.length; i++) {
    const current = [i];
    for (let j = 1; j <= b.length; j++)
      current[j] = Math.min(
        previous[j] + 1,
        current[j - 1] + 1,
        previous[j - 1] + Number(a.charCodeAt(i - 1) !== b.charCodeAt(j - 1)),
      );
    if (Math.min(...current) > k) return 0;
    previous = current;
  }
  const d = previous[b.length];
  return d === 1 ? 0.65 : d === 2 ? 0.4 : 0;
}
function strings(alphabet) {
  let level = [""],
    all = [...level];
  for (let n = 0; n < 6; n++) {
    level = level.flatMap((prefix) => alphabet.map((char) => prefix + char));
    all.push(...level);
  }
  return all;
}
for (const variant of ["rust", "vite"]) {
  test(`${variant}: exhaustive UTF-16 pairs and scratch reuse match full DP`, () => {
    const { fuzzyWeight } = loadRuntime(root, variant);
    for (const alphabet of [
      ["a", "b"],
      ["é", "あ"],
      ["\ud83d", "\ude00"],
    ]) {
      const words = strings(alphabet);
      for (const a of words)
        for (const b of words)
          assert.equal(fuzzyWeight(a, b), oracle(a, b), JSON.stringify([a, b]));
    }
    for (const [a, b] of [
      ["abc", "abxx"],
      ["abc", "axxc"],
      ["configurecomponent0012", "configurecomponent00012"],
      ["préfix😀middleSuffix", "préfix😀midleSuffix"],
      ["a".repeat(10000) + "bc", "a".repeat(10000) + "bd"],
      ["abcdef", "abxyef"],
    ]) {
      // Keep the quadratic oracle bounded for the long-affix case.
      assert.equal(fuzzyWeight(a, b), a.length > 100 ? 0.65 : oracle(a, b));
    }
  });
}
