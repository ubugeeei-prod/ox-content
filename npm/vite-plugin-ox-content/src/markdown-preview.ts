import * as fs from "node:fs/promises";
import * as path from "node:path";
import type { Connect } from "vite";
import { resolveOxContentRoute } from "./dev-server";
import { markdownSourceOutputPath, MARKDOWN_ROUTES } from "./markdown-source";
import type { ResolvedOptions } from "./types";

import { pageRoute, prefersMarkdown } from "./markdown-accept";

/** Serve exactly the companions published by this build, even with stale files in outDir. */
export async function markdownPreviewMiddleware(
  options: ResolvedOptions,
  root: string,
): Promise<Connect.NextHandleFunction> {
  const outDir = path.resolve(root, options.outDir);
  const routes = new Set<string>(
    JSON.parse(await fs.readFile(path.join(outDir, MARKDOWN_ROUTES), "utf8")),
  );
  return async (req, res, next) => {
    if (!req.url || (req.method !== "GET" && req.method !== "HEAD")) return next();
    const match = resolveOxContentRoute(req.url, options);
    if (!match) return next();
    const route = pageRoute(match.pathname, options.ssg.extension);
    const file = markdownSourceOutputPath(outDir, route);
    if (!file || !routes.has(path.relative(outDir, file).split(path.sep).join("/"))) return next();
    res.appendHeader("Vary", "Accept");
    if (!prefersMarkdown(req.headers.accept)) return next();
    try {
      const body = await fs.readFile(file);
      res.setHeader("Content-Type", "text/markdown; charset=utf-8");
      res.setHeader("Content-Length", body.length);
      res.end(req.method === "HEAD" ? undefined : body);
    } catch (error) {
      next(error);
    }
  };
}
