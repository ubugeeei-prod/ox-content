import { createHash } from "node:crypto";
import { writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { runInNewContext } from "node:vm";

type ModuleFactories = Record<string, (...args: unknown[]) => unknown>;

const tweetHtmlUrl = new URL("https://platform.twitter.com/embed/Tweet.html");
const tweetHtml = await fetchText(tweetHtmlUrl);
const tweetChunk = tweetHtml.match(/src="(embed\.Tweet\.[^"]+\.js)"/i)?.[1];
if (!tweetChunk) throw new Error("Tweet.html did not reference an embed.Tweet JavaScript chunk");

const chunkUrl = new URL(tweetChunk, tweetHtmlUrl);
const chunk = await fetchText(chunkUrl);
const factories = findTweetFactories(chunk);
if (factories.length !== 1) {
  throw new Error(`Expected one Tweet.fetch module factory, found ${factories.length}`);
}

const { id: moduleId, source: rawFactory } = factories[0];
const factory = prepareFactory(rawFactory);
const chunkHash = createHash("sha256").update(chunk).digest("hex");
const outputPath = join(
  dirname(fileURLToPath(import.meta.url)),
  "../../npm/vite-plugin-ox-content/src/plugins/twitter/syndication-params.ts",
);

const generated = `// @ts-nocheck
// Generated from ${tweetHtmlUrl.href}
// Tweet chunk: ${tweetChunk}
// Module ID: ${moduleId}; chunk SHA-256: ${chunkHash}
// Run node tools/scripts/refresh-twitter-syndication-module.ts to refresh.
// The snapshot is evaluated locally; no remote bundle is loaded at runtime.

// X's module reads window.Number/window.Math, so expose Node globals under window.
const window = globalThis;
// X's module checks document.head and uses an internal fallback when it is absent.
const document = {};
// This is X's captured webpack module factory that defines the Tweet client export.
// oxfmt-ignore
const factory = ${factory};
// The factory writes its exported values here through webpackRuntime.d.
const xExports = {};
// The captured webpack factory only needs this helper to publish its export.
const webpackRuntime = {
  d: (target, definitions) => {
    for (const [key, getter] of Object.entries(definitions))
      Object.defineProperty(target, key, { enumerable: true, get: getter });
  },
};
// Initialize the captured module and collect its exported Tweet client.
factory({}, xExports, webpackRuntime);
const TweetClient = xExports.Z;
export function generateSyndicationParams(id, lang) {
  const capturedParams = [];
  // Capture Tweet.fetch's request params and satisfy its response check locally.
  const client = new TweetClient({
    get: (_endpoint, requestParams) => {
      capturedParams.push(requestParams);
      return Promise.resolve({ id_str: String(id) });
    },
  });
  return client.Tweet.fetch({ id: String(id), lang: String(lang) }, {}).then(
    () => capturedParams[0],
  );
}
`;

await writeFile(outputPath, generated);
console.log(`Updated ${outputPath}`);
console.log(`Source: ${chunkUrl.href} (module ${moduleId}, sha256 ${chunkHash})`);

async function fetchText(url: URL): Promise<string> {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`Failed to fetch ${url}: HTTP ${response.status}`);
  return response.text();
}

function findTweetFactories(source: string): { id: string; source: string }[] {
  const factories: { id: string; source: string }[] = [];
  const registeredModules: ModuleFactories[] = [];
  const chunkArray = {
    push([_chunkIds, modules]: [unknown, ModuleFactories]) {
      registeredModules.push(modules);
    },
  };

  runInNewContext(source, { self: { webpackChunkembed_iframe: chunkArray } }, { timeout: 1000 });
  if (registeredModules.length !== 1) {
    throw new Error(`Expected one webpack chunk registration, found ${registeredModules.length}`);
  }

  const [moduleFactories] = registeredModules;
  if (!moduleFactories) {
    throw new Error("Tweet chunk did not register webpack module factories");
  }

  for (const [id, factory] of Object.entries(moduleFactories)) {
    const factorySource = factory.toString();
    if (factorySource.includes("tweet-result") && factorySource.includes("TweetTombstone")) {
      factories.push({ id, source: `${id}:${factorySource}` });
    }
  }

  return factories;
}

function prepareFactory(source: string): string {
  const assignModule = source.match(/var i=n\((\d+)\);/);
  if (!assignModule)
    throw new Error("Tweet.fetch factory no longer has the expected Object.assign import");

  return source.replace(/^\d+:/, "").replace(assignModule[0], "var i={Z:Object.assign};");
}
