import fs from "node:fs";
import path from "node:path";

function rawTemplate(file) {
  const text = fs.readFileSync(file, "utf8");
  const start = text.indexOf("String.raw`");
  const end = text.indexOf("`;", start);
  if (start < 0 || end < 0) throw new Error(`Missing runtime template: ${file}`);
  return Function(`return ${text.slice(start, end + 1)}`)();
}

export function loadRuntime(root, variant, index = {}) {
  const base = path.join(root, "npm/vite-plugin-ox-content/src/search");
  let source =
    variant === "vite"
      ? [
          rawTemplate(path.join(base, "local-runtime-query.ts")),
          rawTemplate(path.join(base, "local-runtime-rich.ts")),
          ...(fs.existsSync(path.join(base, "local-runtime-fuzzy.ts"))
            ? [rawTemplate(path.join(base, "local-runtime-fuzzy.ts"))]
            : []),
          rawTemplate(path.join(base, "local-runtime.ts")),
        ].join("\n")
      : fs.readFileSync(path.join(root, "crates/ox_content_search/src/search-runtime.js"), "utf8");
  source = source.replace(
    "// __OX_CONTENT_FUZZY_RUNTIME__",
    fs.existsSync(path.join(root, "crates/ox_content_search/src/fuzzy-runtime.js"))
      ? fs
          .readFileSync(path.join(root, "crates/ox_content_search/src/fuzzy-runtime.js"), "utf8")
          .trimEnd()
      : "",
  );
  source = source
    .replaceAll("__OX_CONTENT_SEARCH_OPTIONS__", '{"limit":10,"prefix":false,"fuzzy":true}')
    .replaceAll("__OX_CONTENT_SEARCH_INDEX_PATH__", '"/index.json"')
    .replace(/^export \{[^\n]+\};?$/gm, "")
    .replace(/export default \{[\s\S]*?\};?/g, "")
    .replace(/^export (?=(?:async )?function|const|let)/gm, "");
  return Function(
    "fetch",
    source + "\n;return {fuzzyWeight, search};",
  )(async () => ({ json: async () => index }));
}
