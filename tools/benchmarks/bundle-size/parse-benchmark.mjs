/**
 * Parse/Render speed benchmark
 * Measures parse and render throughput for markdown libraries
 */

import { spawnSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { cpus, totalmem } from "node:os";
import { performance } from "node:perf_hooks";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { loadMizchiMarkdownNativeBenchmarks } from "../mizchi-markdown-native.mjs";

const __dirname = dirname(fileURLToPath(import.meta.url));
const BUN_BENCHMARK_SCRIPT = join(__dirname, "parse-benchmark-bun.mjs");
// Resolved relative to this script (not process.cwd()) so the CI flow that
// copies benchmark scripts into the base checkout keeps working.
const NATIVE_COMPETITORS_DIR = join(__dirname, "..", "native-competitors");
const NATIVE_COMPETITORS_MANIFEST = join(NATIVE_COMPETITORS_DIR, "Cargo.toml");
// cargo honors CARGO_TARGET_DIR over the manifest-relative default target/
// directory. The CI benchmark job sets it (to share the sticky cache), so the
// binary must be resolved from wherever cargo will actually put it. A relative
// CARGO_TARGET_DIR is resolved against this script's directory, which is also
// the cwd the cargo subprocesses run under.
const NATIVE_COMPETITORS_TARGET_DIR = process.env.CARGO_TARGET_DIR
  ? resolve(__dirname, process.env.CARGO_TARGET_DIR)
  : join(NATIVE_COMPETITORS_DIR, "target");
const NATIVE_COMPETITORS_BINARY = join(
  NATIVE_COMPETITORS_TARGET_DIR,
  "release",
  process.platform === "win32"
    ? "ox-content-native-competitors.exe"
    : "ox-content-native-competitors",
);
const options = parseOptions(process.argv.slice(2));

/**
 * @typedef {Object} BenchmarkOptions
 * @property {string | null} jsonPath
 * @property {number} runs
 */

// Sample markdown content for benchmarking
const sampleMarkdown = `
# Heading 1

This is a paragraph with **bold** and *italic* text.

## Heading 2

- List item 1
- List item 2
  - Nested item
- List item 3

### Code Block

\`\`\`javascript
function hello() {
  console.log("Hello, World!");
}
\`\`\`

> This is a blockquote
> with multiple lines

| Header 1 | Header 2 |
|----------|----------|
| Cell 1   | Cell 2   |
| Cell 3   | Cell 4   |

Here's a [link](https://example.com) and an image: ![alt](image.png)

---

Final paragraph with \`inline code\` and more text.
`;

const SIZE_SPECS = [
  { name: "small", repeats: 1, iterations: 100 },
  { name: "medium", repeats: 10, iterations: 50 },
  { name: "large", repeats: 100, iterations: 20 },
  // ~1 MB document: stresses parsers at a scale typical of a large
  // single-file handbook chapter or a concatenated docs bundle.
  { name: "huge", repeats: 2150, iterations: 5 },
];

// Repeat the sample to create larger documents.
const sizes = Object.fromEntries(
  SIZE_SPECS.map(({ name, repeats }) => [name, Array(repeats).fill(sampleMarkdown).join("\n\n")]),
);

/**
 * Benchmark a sync function
 */
function benchmark(name, fn, input, iterations = 100, runs = 1) {
  const samples = [];

  for (let run = 0; run < runs; run++) {
    samples.push(benchmarkOnce(fn, input, iterations));
  }

  return {
    name,
    ...medianSample(samples),
    samples,
  };
}

/**
 * @param {string[]} args
 * @returns {BenchmarkOptions}
 */
function parseOptions(args) {
  /** @type {BenchmarkOptions} */
  const parsed = {
    jsonPath: null,
    runs: 1,
  };

  for (let index = 0; index < args.length; index++) {
    const arg = args[index];
    if (arg === "--json") {
      parsed.jsonPath = readOptionValue(args, ++index, "--json");
      continue;
    }
    if (arg.startsWith("--json=")) {
      parsed.jsonPath = readInlineOptionValue(arg, "--json");
      continue;
    }
    if (arg === "--runs") {
      parsed.runs = readPositiveIntegerOption(args, ++index, "--runs");
      continue;
    }
    if (arg.startsWith("--runs=")) {
      parsed.runs = readPositiveIntegerInlineOption(arg, "--runs");
      continue;
    }
    if (arg === "--help" || arg === "-h") {
      printUsage();
      process.exit(0);
    }

    throw new Error(`Unknown argument: ${arg}`);
  }

  return parsed;
}

function benchmarkOnce(fn, input, iterations) {
  // Warmup
  for (let i = 0; i < 5; i++) {
    fn(input);
  }

  const start = performance.now();
  for (let i = 0; i < iterations; i++) {
    fn(input);
  }
  const elapsed = performance.now() - start;

  const avgMs = elapsed / iterations;
  const opsPerSec = 1000 / avgMs;

  return {
    opsPerSec,
    avgMs,
    throughputMBs: (input.length / 1024 / 1024) * opsPerSec,
  };
}

/**
 * @param {string[]} args
 * @param {number} index
 * @param {string} optionName
 * @returns {string}
 */
function readOptionValue(args, index, optionName) {
  const value = args[index];
  if (!value || value.startsWith("--")) {
    throw new Error(`${optionName} requires a file path`);
  }

  return value;
}

/**
 * @param {string[]} args
 * @param {number} index
 * @param {string} optionName
 * @returns {number}
 */
function readPositiveIntegerOption(args, index, optionName) {
  return parsePositiveInteger(readOptionValue(args, index, optionName), optionName);
}

/**
 * @param {string} arg
 * @param {string} optionName
 * @returns {string}
 */
function readInlineOptionValue(arg, optionName) {
  const value = arg.slice(`${optionName}=`.length);
  if (!value) {
    throw new Error(`${optionName} requires a file path`);
  }

  return value;
}

/**
 * @param {string} arg
 * @param {string} optionName
 * @returns {number}
 */
function readPositiveIntegerInlineOption(arg, optionName) {
  return parsePositiveInteger(readInlineOptionValue(arg, optionName), optionName);
}

function parsePositiveInteger(value, optionName) {
  const parsed = Number.parseInt(value, 10);
  if (!Number.isSafeInteger(parsed) || parsed < 1 || String(parsed) !== value) {
    throw new Error(`${optionName} requires a positive integer`);
  }

  return parsed;
}

function medianSample(samples) {
  const sorted = [...samples].sort((a, b) => a.opsPerSec - b.opsPerSec);
  return sorted[Math.floor(sorted.length / 2)];
}

function collectEnvironment() {
  const cpuList = cpus();
  const firstCpu = cpuList[0];

  return {
    node: process.version,
    v8: process.versions.v8,
    bun: null,
    platform: process.platform,
    arch: process.arch,
    ci: process.env.CI === "true",
    runnerName: process.env.RUNNER_NAME ?? null,
    runnerOs: process.env.RUNNER_OS ?? null,
    runnerArch: process.env.RUNNER_ARCH ?? null,
    runnerLabel: process.env.OX_CONTENT_BENCHMARK_RUNNER ?? null,
    cpuModel: firstCpu?.model ?? null,
    cpuCount: cpuList.length,
    totalMemoryGB: Number((totalmem() / 1024 ** 3).toFixed(2)),
  };
}

function printUsage() {
  console.log(`Usage: node parse-benchmark.mjs [--json <path>] [--runs <count>]

Options:
  --json <path>  Write benchmark results as JSON
  --runs <count> Use the median result from repeated runs
  -h, --help     Show this help message`);
}

/**
 * Benchmark an async function
 */
async function benchmarkAsync(name, fn, input, iterations = 100) {
  const samples = [];

  for (let run = 0; run < options.runs; run++) {
    samples.push(await benchmarkAsyncOnce(fn, input, iterations));
  }

  return {
    name,
    ...medianSample(samples),
    samples,
  };
}

async function benchmarkAsyncOnce(fn, input, iterations) {
  // Warmup
  for (let i = 0; i < 5; i++) {
    await fn(input);
  }

  const start = performance.now();
  for (let i = 0; i < iterations; i++) {
    await fn(input);
  }
  const elapsed = performance.now() - start;

  const avgMs = elapsed / iterations;
  const opsPerSec = 1000 / avgMs;

  return {
    opsPerSec,
    avgMs,
    throughputMBs: (input.length / 1024 / 1024) * opsPerSec,
  };
}

/**
 * Print benchmark results table
 */
function printTable(title, results) {
  console.log(`\n### ${title}\n`);

  // Calculate dynamic column widths
  const nameWidth = Math.max(7, ...results.map((r) => r.name.length)); // min 7 for "Library"
  const opsWidth = 10;
  const avgWidth = 9;
  const throughputWidth = 11;
  const ratioWidth = 7;

  // Print header
  const header = `| ${"Library".padEnd(nameWidth)} | ${"ops/sec".padStart(opsWidth)} | ${"avg time".padStart(avgWidth)} | ${"throughput".padStart(throughputWidth)} | ${"ratio".padStart(ratioWidth)} |`;
  const separator = `|${"-".repeat(nameWidth + 2)}|${"-".repeat(opsWidth + 2)}|${"-".repeat(avgWidth + 2)}|${"-".repeat(throughputWidth + 2)}|${"-".repeat(ratioWidth + 2)}|`;
  console.log(header);
  console.log(separator);

  // Find the fastest (highest ops/sec) for ratio calculation
  const validResults = results.filter((r) => !r.error && r.opsPerSec > 0);
  const fastest = Math.max(...validResults.map((r) => r.opsPerSec));

  for (const result of results) {
    if (result.error) {
      console.log(
        `| ${result.name.padEnd(nameWidth)} | ${"Error".padStart(opsWidth)} | ${"-".padStart(avgWidth)} | ${"-".padStart(throughputWidth)} | ${"-".padStart(ratioWidth)} |`,
      );
      continue;
    }
    const name = result.name.padEnd(nameWidth);
    const opsPerSec = result.opsPerSec.toFixed(0).padStart(opsWidth);
    const avgMs = (result.avgMs.toFixed(2) + "ms").padStart(avgWidth);
    const throughput = (result.throughputMBs.toFixed(2) + " MB/s").padStart(throughputWidth);
    const ratio = (fastest / result.opsPerSec).toFixed(2) + "x";
    console.log(
      `| ${name} | ${opsPerSec} | ${avgMs} | ${throughput} | ${ratio.padStart(ratioWidth)} |`,
    );
  }
}

function loadBunMarkdownBenchmarks() {
  const version = spawnSync("bun", ["--version"], {
    cwd: __dirname,
    encoding: "utf8",
  });

  if (version.status !== 0) {
    return null;
  }

  const run = spawnSync("bun", [BUN_BENCHMARK_SCRIPT, "--runs", String(options.runs)], {
    cwd: __dirname,
    encoding: "utf8",
  });

  if (run.status !== 0) {
    const details = run.stderr.trim() || run.stdout.trim();
    // `Bun.markdown` only exists in Bun >= 1.3.8. On an older bun the helper
    // throws this exact message; call it out so the missing Bun.markdown row
    // is traced to the bun version rather than read as a transient failure.
    if (details.includes("Bun.markdown is not available")) {
      console.warn(
        `Bun ${version.stdout.trim()} predates Bun.markdown (added in 1.3.8); ` +
          "skipping Bun.markdown comparisons. Upgrade bun to include it.",
      );
    } else {
      console.warn(`Failed to run Bun benchmark helper: ${details}`);
    }
    return null;
  }

  try {
    return {
      version: version.stdout.trim(),
      ...JSON.parse(run.stdout),
    };
  } catch (error) {
    console.warn(`Failed to parse Bun benchmark output: ${String(error)}`);
    return null;
  }
}

/**
 * Native Rust competitor rows (Grok Build's markdown stack and plain
 * pulldown-cmark), injected via subprocess the same way as Bun.markdown:
 * build the standalone cargo crate in `tools/benchmarks/native-competitors/`, run
 * its binary under the shared benchmark protocol, and parse the JSON rows it
 * prints. Unlike the Bun helper it emits an ARRAY of rows per size, since it
 * measures multiple competitors. Any failure (no cargo, build error, bad
 * output) skips the rows instead of failing the benchmark.
 */
function loadNativeCompetitorBenchmarks() {
  const version = spawnSync("cargo", ["--version"], {
    cwd: __dirname,
    encoding: "utf8",
  });

  if (version.status !== 0) {
    return null;
  }

  const build = spawnSync(
    "cargo",
    ["build", "--release", "--quiet", "--manifest-path", NATIVE_COMPETITORS_MANIFEST],
    {
      cwd: __dirname,
      encoding: "utf8",
    },
  );

  if (build.status !== 0) {
    const details = (build.stderr ?? "").trim() || (build.stdout ?? "").trim();
    console.warn(`Failed to build native competitor benchmarks: ${details}`);
    return null;
  }

  const run = spawnSync(NATIVE_COMPETITORS_BINARY, ["--runs", String(options.runs)], {
    cwd: __dirname,
    encoding: "utf8",
  });

  if (run.status !== 0) {
    const details = (run.stderr ?? "").trim() || (run.stdout ?? "").trim();
    console.warn(`Failed to run native competitor benchmarks: ${details}`);
    return null;
  }

  try {
    return JSON.parse(run.stdout);
  } catch (error) {
    console.warn(`Failed to parse native competitor benchmark output: ${String(error)}`);
    return null;
  }
}

async function runBenchmarks() {
  console.log("Parse/Render Speed Benchmark");
  console.log("============================\n");
  if (options.runs > 1) {
    console.log(`Using median of ${options.runs} runs\n`);
  }

  const report = {
    name: "Parse/Render Speed Benchmark",
    generatedAt: new Date().toISOString(),
    runs: options.runs,
    environment: collectEnvironment(),
    sizes: {},
  };

  // Import libraries
  const { markdownToMdast, markdownToHtml } = await import("@picomark/node");
  const { marked } = await import("marked");
  const { Lexer: MarkedLexer } = await import("marked");
  const MarkdownIt = (await import("markdown-it")).default;
  const { init: initMd4w, mdToHtml, mdToJSON } = await import("md4w");
  const { parseAST: md4xParseAST, renderToHtml: md4xRenderToHtml } = await import("md4x/napi");
  const { micromark } = await import("micromark");
  const { unified } = await import("unified");
  const remarkParse = (await import("remark-parse")).default;
  const remarkHtml = (await import("remark-html")).default;
  await initMd4w();

  // satteri is an optional comparison target. It may be missing when the
  // benchmark runs against an older checkout (e.g. the CI base ref that
  // predates this dependency), so load it defensively like @ox-content/napi.
  let satteri = null;
  try {
    satteri = await import("satteri");
    console.log("Using satteri\n");
  } catch {
    console.log("satteri not available, skipping satteri comparisons\n");
  }

  // Wasm arena. md4x ships a wasm build alongside its NAPI one; ours is the
  // wasm-pack output under crates/ox_content_wasm/pkg, which is generated
  // (`vp run build:wasm`) rather than checked in — load both defensively so
  // the benchmark still runs on a checkout without the artifacts.
  let md4xWasm = null;
  try {
    md4xWasm = await import("md4x/wasm");
    await md4xWasm.init();
    console.log("Using md4x/wasm\n");
  } catch {
    md4xWasm = null;
    console.log("md4x/wasm not available, skipping\n");
  }

  let oxWasmRender = null;
  try {
    const pkgDir = new URL("../../../crates/ox_content_wasm/pkg/", import.meta.url);
    const oxWasm = await import(new URL("ox_content_wasm.js", pkgDir).href);
    const wasmBytes = readFileSync(new URL("ox_content_wasm_bg.wasm", pkgDir));
    await oxWasm.default({ module_or_path: wasmBytes });
    // serde-wasm-bindgen returns a Map by default; probe once so the hot
    // benchmark closure does no shape checks.
    const probe = oxWasm.parseAndRender("# probe");
    oxWasmRender =
      probe instanceof Map
        ? (input) => oxWasm.parseAndRender(input).get("html")
        : (input) => oxWasm.parseAndRender(input).html;
    console.log("Using @ox-content/wasm (crates/ox_content_wasm/pkg)\n");
  } catch {
    oxWasmRender = null;
    console.log("@ox-content/wasm pkg not built (vp run build:wasm), skipping\n");
  }

  // @mizchi/markdown (markdown.mbt) ships separate JS, Wasm, and native
  // runtimes. Load each defensively so copied base benchmarks still run if a
  // checkout predates one of the package exports or the native toolchain.
  let mizchiJs = null;
  try {
    mizchiJs = await import("@mizchi/markdown");
    console.log("Using @mizchi/markdown (js)\n");
  } catch {
    console.log("@mizchi/markdown not available, skipping mizchi JS comparisons\n");
  }

  let mizchiWasm = null;
  try {
    mizchiWasm = await import("@mizchi/markdown/wasm");
    console.log("Using @mizchi/markdown (wasm)\n");
  } catch {
    console.log("@mizchi/markdown/wasm not available, skipping mizchi Wasm comparisons\n");
  }

  // TanStack Markdown exposes separate parser and HTML renderer entry points.
  // Load them defensively because PR CI copies this head benchmark script into
  // the base checkout, where the dependency may not exist yet.
  let tanstackMarkdown = null;
  try {
    const [{ parseMarkdown }, { renderHtml }] = await Promise.all([
      import("@tanstack/markdown/parser"),
      import("@tanstack/markdown/html"),
    ]);
    tanstackMarkdown = { parseMarkdown, renderHtml };
    console.log("Using @tanstack/markdown\n");
  } catch {
    console.log("@tanstack/markdown not available, skipping TanStack Markdown comparisons\n");
  }

  // markdown-it-ts is a TypeScript rewrite with the familiar markdown-it
  // parse/render API. Keep the import optional for the copied base script in
  // PR benchmark runs, just like the other newly added comparison targets.
  let MarkdownItTs = null;
  try {
    MarkdownItTs = (await import("markdown-it-ts")).default;
    console.log("Using markdown-it-ts\n");
  } catch {
    console.log("markdown-it-ts not available, skipping markdown-it-ts comparisons\n");
  }

  // @astrojs/markdown-remark is the Markdown renderer Astro uses internally
  // (remark/rehype under the hood). Its processor renders asynchronously, so
  // it only joins the async render comparison. Loaded defensively like the
  // others so an older checkout without the dependency skips it.
  let astroProcessor = null;
  try {
    const { createMarkdownProcessor } = await import("@astrojs/markdown-remark");
    astroProcessor = await createMarkdownProcessor({});
    console.log("Using @astrojs/markdown-remark (Astro)\n");
  } catch {
    console.log("@astrojs/markdown-remark not available, skipping Astro comparisons\n");
  }

  // Try to import NAPI
  let napi = null;
  try {
    napi = await import("@ox-content/napi");
    console.log("Using @ox-content/napi (Native)\n");
  } catch {
    console.log("@ox-content/napi not available\n");
  }

  const bunMarkdown = loadBunMarkdownBenchmarks();
  if (bunMarkdown) {
    report.environment.bun = bunMarkdown.version;
    console.log(`Using Bun.markdown (Bun ${bunMarkdown.version})\n`);
  } else {
    console.log("bun not available, skipping Bun.markdown comparisons\n");
  }

  const nativeCompetitors = loadNativeCompetitorBenchmarks();
  if (nativeCompetitors) {
    console.log("Using native Rust competitors (pulldown-cmark, Grok Build markdown)\n");
  } else {
    console.log("native competitors not available, skipping\n");
  }

  const mizchiNative = loadMizchiMarkdownNativeBenchmarks({
    sampleMarkdown,
    sizeSpecs: SIZE_SPECS,
    runs: options.runs,
  });
  if (mizchiNative) {
    console.log("Using @mizchi/markdown (native)\n");
  } else {
    console.log("@mizchi/markdown native benchmark not available, skipping\n");
  }

  const md = new MarkdownIt();
  const mdTs = MarkdownItTs ? MarkdownItTs() : null;
  const remarkParseProcessor = unified().use(remarkParse);
  const remarkFullProcessor = unified().use(remarkParse).use(remarkHtml);

  // Define parsers (parse only)
  const parsers = [];

  if (napi) {
    parsers.push({
      name: "@ox-content/napi",
      fn: (input) => napi.parse(input),
    });
  }

  parsers.push(
    { name: "picomark", fn: (input) => markdownToMdast(input) },
    { name: "marked", fn: (input) => MarkedLexer.lex(input) },
    { name: "md4w (md4c)", fn: (input) => mdToJSON(input) },
    { name: "md4x (napi)", fn: (input) => md4xParseAST(input) },
    { name: "markdown-it", fn: (input) => md.parse(input, {}) },
    { name: "remark", fn: (input) => remarkParseProcessor.parse(input) },
  );

  if (md4xWasm) {
    parsers.push({
      name: "md4x (wasm)",
      fn: (input) => md4xWasm.parseAST(input),
    });
  }

  if (satteri) {
    parsers.push({
      name: "satteri",
      fn: (input) => satteri.markdownToMdast(input),
    });
  }

  if (mizchiJs) {
    parsers.push({
      name: "@mizchi/markdown (js)",
      fn: (input) => mizchiJs.parse(input),
    });
  }

  if (mizchiWasm) {
    parsers.push({
      name: "@mizchi/markdown (wasm)",
      fn: (input) => mizchiWasm.parse(input),
    });
  }

  if (tanstackMarkdown) {
    parsers.push({
      name: "@tanstack/markdown",
      fn: (input) => tanstackMarkdown.parseMarkdown(input),
    });
  }

  if (mdTs) {
    parsers.push({
      name: "markdown-it-ts",
      fn: (input) => mdTs.parse(input, {}),
    });
  }

  // Define renderers (parse + render)
  const renderers = [];

  if (napi) {
    renderers.push({
      name: "@ox-content/napi",
      fn: (input) => napi.parseAndRender(input).html,
    });
  }

  renderers.push(
    { name: "picomark", fn: (input) => markdownToHtml(input) },
    { name: "marked", fn: (input) => marked(input) },
    { name: "md4w (md4c)", fn: (input) => mdToHtml(input) },
    { name: "md4x (napi)", fn: (input) => md4xRenderToHtml(input) },
    { name: "markdown-it", fn: (input) => md.render(input) },
    { name: "micromark", fn: (input) => micromark(input) },
    {
      name: "remark",
      fn: (input) => remarkFullProcessor.processSync(input).toString(),
    },
  );

  if (oxWasmRender) {
    renderers.push({ name: "@ox-content/wasm", fn: oxWasmRender });
  }

  if (md4xWasm) {
    renderers.push({
      name: "md4x (wasm)",
      fn: (input) => md4xWasm.renderToHtml(input),
    });
  }

  if (satteri) {
    renderers.push({
      name: "satteri",
      fn: (input) => satteri.markdownToHtml(input),
    });
  }

  if (mizchiJs) {
    renderers.push({
      name: "@mizchi/markdown (js)",
      fn: (input) => mizchiJs.toHtml(input),
    });
  }

  if (mizchiWasm) {
    renderers.push({
      name: "@mizchi/markdown (wasm)",
      fn: (input) => mizchiWasm.toHtml(input),
    });
  }

  if (tanstackMarkdown) {
    renderers.push({
      name: "@tanstack/markdown",
      fn: (input) => tanstackMarkdown.renderHtml(input),
    });
  }

  if (mdTs) {
    renderers.push({
      name: "markdown-it-ts",
      fn: (input) => mdTs.render(input),
    });
  }

  // Define async renderers
  const asyncRenderers = [];

  if (napi?.parseAndRenderAsync) {
    asyncRenderers.push({
      name: "@ox-content/napi (async)",
      fn: (input) => napi.parseAndRenderAsync(input),
    });
  }

  if (astroProcessor) {
    asyncRenderers.push({
      name: "@astrojs/markdown-remark",
      fn: (input) => astroProcessor.render(input),
    });
  }

  for (const { name: sizeName, iterations } of SIZE_SPECS) {
    const content = sizes[sizeName];
    const sizeKB = (content.length / 1024).toFixed(1);
    console.log(`\n## ${sizeName.toUpperCase()} (${sizeKB} KB)`);

    const suites = {};

    // Parse only benchmark
    const parseResults = [];
    for (const parser of parsers) {
      try {
        const result = benchmark(parser.name, parser.fn, content, iterations, options.runs);
        parseResults.push(result);
      } catch {
        parseResults.push({ name: parser.name, error: true });
      }
    }
    const nativeParseRows = nativeCompetitors?.parse?.[sizeName];
    if (Array.isArray(nativeParseRows)) {
      parseResults.push(...nativeParseRows);
    }
    const mizchiNativeParseRows = mizchiNative?.parse?.[sizeName];
    if (Array.isArray(mizchiNativeParseRows)) {
      parseResults.push(...mizchiNativeParseRows);
    }
    parseResults.sort((a, b) => (b.opsPerSec || 0) - (a.opsPerSec || 0));
    suites.parseOnly = parseResults;
    printTable("Parse Only", parseResults);

    // Parse + Render benchmark
    const renderResults = [];
    for (const renderer of renderers) {
      try {
        const result = benchmark(renderer.name, renderer.fn, content, iterations, options.runs);
        renderResults.push(result);
      } catch {
        renderResults.push({ name: renderer.name, error: true });
      }
    }
    if (bunMarkdown?.render?.[sizeName]) {
      renderResults.push(bunMarkdown.render[sizeName]);
    }
    const nativeRenderRows = nativeCompetitors?.render?.[sizeName];
    if (Array.isArray(nativeRenderRows)) {
      renderResults.push(...nativeRenderRows);
    }
    const mizchiNativeRenderRows = mizchiNative?.render?.[sizeName];
    if (Array.isArray(mizchiNativeRenderRows)) {
      renderResults.push(...mizchiNativeRenderRows);
    }
    renderResults.sort((a, b) => (b.opsPerSec || 0) - (a.opsPerSec || 0));
    suites.parseAndRender = renderResults;
    printTable("Parse + Render", renderResults);

    // Async benchmark (only for the large and ~1 MB cases, where offloading
    // to a worker thread can actually pay for its overhead)
    if (asyncRenderers.length > 0 && (sizeName === "large" || sizeName === "huge")) {
      const asyncResults = [];
      for (const renderer of asyncRenderers) {
        try {
          const result = await benchmarkAsync(renderer.name, renderer.fn, content, iterations);
          asyncResults.push(result);
        } catch {
          asyncResults.push({ name: renderer.name, error: true });
        }
      }
      asyncResults.sort((a, b) => (b.opsPerSec || 0) - (a.opsPerSec || 0));
      suites.parseAndRenderAsync = asyncResults;
      printTable("Parse + Render (Async/Worker Thread)", asyncResults);
    }

    report.sizes[sizeName] = {
      bytes: content.length,
      sizeKB: Number(sizeKB),
      iterations,
      runs: options.runs,
      suites,
    };
  }

  console.log("\n\n*Higher ops/sec and throughput = better.*");

  return report;
}

runBenchmarks()
  .then((report) => {
    if (options.jsonPath) {
      writeFileSync(options.jsonPath, `${JSON.stringify(report, null, 2)}\n`);
      console.log(`\nWrote benchmark JSON to ${options.jsonPath}`);
    }
  })
  .catch((error) => {
    console.error(error);
    process.exitCode = 1;
  });
