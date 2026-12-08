import { afterEach, describe, expect, it } from "vite-plus/test";
import * as fs from "node:fs/promises";
import * as os from "node:os";
import * as path from "node:path";
import { oxContent } from "./index";

const tempDirs: string[] = [];

afterEach(async () => {
  await Promise.all(tempDirs.splice(0).map((dir) => fs.rm(dir, { recursive: true, force: true })));
});

describe("search document urls", () => {
  async function servedUrls(options: Parameters<typeof oxContent>[0]) {
    const plugins = oxContent(options);
    const search = plugins.find((plugin) => plugin.name === "ox-content:search");
    if (!search?.configureServer) {
      throw new Error("search plugin should expose configureServer");
    }
    let middleware:
      | ((req: unknown, res: unknown, next: (err?: unknown) => void) => Promise<void> | void)
      | undefined;
    (search.configureServer as (server: unknown) => void)({
      middlewares: { use: (handler: typeof middleware) => (middleware = handler) },
      watcher: { on: () => {} },
    });
    let body = "";
    await middleware?.(
      { url: `${options?.base ?? "/"}search-index.json` },
      { setHeader: () => {}, end: (chunk: string) => (body = chunk) },
      (err) => {
        throw err ?? new Error("search index request fell through");
      },
    );
    const index = JSON.parse(body) as { documents: Array<{ id: string; url: string }> };
    return Object.fromEntries(index.documents.map((doc) => [doc.id, doc.url]));
  }

  async function writeDocs() {
    const srcDir = await fs.mkdtemp(path.join(os.tmpdir(), "ox-content-search-urls-"));
    tempDirs.push(srcDir);
    await fs.mkdir(path.join(srcDir, "hoge"), { recursive: true });
    await fs.writeFile(path.join(srcDir, "index.md"), "# My Docs\n", "utf-8");
    await fs.writeFile(path.join(srcDir, "hoge", "index.md"), "# Hoge\n", "utf-8");
    await fs.writeFile(path.join(srcDir, "guide.md"), "# Guide\n", "utf-8");
    return srcDir;
  }

  it("points at the generated SSG page files", async () => {
    const srcDir = await writeDocs();

    expect(await servedUrls({ srcDir, base: "/docs/", search: true })).toEqual({
      index: "/docs/index.html",
      "hoge/index": "/docs/hoge/index.html",
      guide: "/docs/guide/index.html",
    });
  });

  it("follows a custom SSG page extension", async () => {
    const srcDir = await writeDocs();

    expect(await servedUrls({ srcDir, search: true, ssg: { extension: ".htm" } })).toEqual({
      index: "/index.htm",
      "hoge/index": "/hoge/index.htm",
      guide: "/guide/index.htm",
    });
  });

  it("keeps extensionless document routes when SSG is off", async () => {
    const srcDir = await writeDocs();

    expect(await servedUrls({ srcDir, search: true, ssg: false })).toEqual({
      index: "/index",
      "hoge/index": "/hoge/index",
      guide: "/guide",
    });
  });
});
