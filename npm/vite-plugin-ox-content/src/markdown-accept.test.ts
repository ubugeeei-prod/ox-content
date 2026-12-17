import { markdownPreviewMiddleware } from "./markdown-preview";
import { prefersMarkdown } from "./markdown-accept";
import { createOxContentRouter } from "./dev-server";
import * as fs from "node:fs/promises";
import { describe, expect, it } from "vite-plus/test";
import * as path from "node:path";
import { createDevServerCache, createDevServerMiddleware } from "./dev-server";
import { buildSsg } from "./ssg";
import { makeSite, ssgOptions, dispatch } from "../test/fixtures/markdown-source";
describe("Accept negotiation", () => {
  it("requires an explicit acceptable range with sufficient weight", () => {
    for (const value of [
      null,
      "*/*",
      "text/*",
      "text/markdown;q=0",
      "text/markdown;q=bad",
      "text/html, text/markdown;q=0.7",
    ]) {
      expect(prefersMarkdown(value)).toBe(false);
    }
    expect(prefersMarkdown("Text/Markdown; charset=utf-8, text/html;q=0.5")).toBe(true);
    expect(prefersMarkdown("text/markdown;q=0.9, text/html;q=0, */*")).toBe(true);
  });

  it("keeps HTML as default and varies cached pages on opt-in only", async () => {
    const root = await makeSite({
      "index.md": "hidden",
      "guide.md": "# Guide",
      "draft.md": "---\ndraft: true\n---\nSecret",
    });
    for (const enabled of [false, true]) {
      const options = ssgOptions({ markdownSource: enabled ? { accept: true } : true });
      const router = createOxContentRouter(options, root);
      const request = (url: string, accept: string, method = "GET") =>
        router.fetch(new Request("http://localhost" + url, { method, headers: { accept } }));
      for (const accept of ["*/*", "text/markdown", "text/html"]) {
        const response = await request("/guide/", accept);
        expect(response?.headers.get("vary")).toBe(enabled ? "Accept" : null);
        if (enabled && accept === "text/markdown") expect(await response?.text()).toBe("# Guide");
        else expect(response?.headers.get("content-type")).toBe("text/html");
      }
      if (!enabled) continue;
      expect(await (await request("/", "text/markdown"))?.text()).toBe("hidden");
      expect((await request("/draft", "text/markdown"))?.status).toBe(404);
      const head = await request("/guide", "text/markdown", "HEAD");
      expect(head?.headers.get("content-type")).toContain("text/markdown");
      expect(await head?.text()).toBe("");
    }
  });

  it("serves only published sources in dev and preview with base and permalinks", async () => {
    const source = "---\npermalink: /start\n---\n# 文";
    const root = await makeSite({
      "guide.md": source,
      "hidden.md": "---\nunlisted: true\n---\nsecret",
    });
    const options = ssgOptions({
      base: "/docs/",
      ssgExtension: ".htm",
      permalinks: { enabled: true },
      markdownSource: { accept: true },
    });
    await buildSsg(options, root);
    await fs.writeFile(path.join(root, "dist/hidden.md"), "stale");
    const preview = await markdownPreviewMiddleware(options, root);
    for (const serve of [
      createDevServerMiddleware(options, root, createDevServerCache()),
      preview,
    ]) {
      const result = await dispatch(serve, "/docs/start/index.htm?q=1", "text/markdown");
      expect(result).toMatchObject({
        status: 200,
        type: "text/markdown; charset=utf-8",
        vary: "Accept",
        body: source,
      });
    }
    await expect(dispatch(preview, "/docs/hidden", "text/markdown")).rejects.toThrow("next()");
    await expect(dispatch(preview, "/docs/start", "text/html")).rejects.toThrow("next()");
  });
});
