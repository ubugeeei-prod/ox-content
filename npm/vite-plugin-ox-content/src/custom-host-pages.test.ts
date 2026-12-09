import * as fs from "node:fs/promises";
import * as http from "node:http";
import type { AddressInfo } from "node:net";
import * as os from "node:os";
import * as path from "node:path";
import { afterEach, describe, expect, it } from "vite-plus/test";
import { build as viteBuild, createServer, type InlineConfig, type ViteDevServer } from "vite";
import { oxContentCustomHost, type OxContentCustomHostOptions } from ".";

const tempDirs: string[] = [];
const activeServers: ViteDevServer[] = [];
const activeListeners: http.Server[] = [];

afterEach(async () => {
  await Promise.all(
    activeListeners.splice(0).map((server) => new Promise((done) => server.close(done))),
  );
  await Promise.all(activeServers.splice(0).map((server) => server.close().catch(() => {})));
  await Promise.all(tempDirs.splice(0).map((dir) => fs.rm(dir, { recursive: true, force: true })));
});

const PAGES: Record<string, string> = {
  "index.ts": `export default (ctx) => "home:" + ctx.pathname + ":" + ctx.outputPath;`,
  "about/index.ts": `export function render(ctx) { return { html: "about:" + ctx.pathname }; }`,
  "about/data.ts": `export const value = "colocated";`,
  "404.html.ts": `export default () => ({ html: "missing", status: 404 });`,
  "_layout.ts": `export default () => "never";`,
  "blog/[slug]/index.ts": `
import { posts } from "../../_posts";
export function getStaticPaths() {
  return posts.map((post) => ({ params: { slug: post.slug }, props: post }));
}
export function render(ctx, { params, props }) {
  globalThis.__oxPageRenders = (globalThis.__oxPageRenders ?? 0) + 1;
  return { html: "post:" + params.slug + ":" + props.title + ":" + ctx.outputPath };
}`,
  "blog/[slug].md.ts": `
import { posts } from "../_posts";
export const getStaticPaths = () => posts.map((post) => ({ params: { slug: post.slug } }));
export const render = (ctx) => ({ text: "# " + ctx.params.slug, contentType: "text/markdown" });`,
  "_posts.ts": `export const posts = [{ slug: "hello", title: "Hello" }, { slug: "world", title: "World" }];`,
};

describe("custom host file-based pages", () => {
  it("builds static, dynamic, and companion pages alongside host routes", async () => {
    const root = await createProject();
    await fs.writeFile(
      path.join(root, "src", "host.ts"),
      `export default { routes: [{ path: "/feed.json", render: () => ({ text: "[]", contentType: "application/json" }) }] };`,
    );
    await viteBuild(config(root, { host: "./src/host.ts" }));

    const read = (file: string) => fs.readFile(path.join(root, "dist", file), "utf8");
    await expect(read("index.html")).resolves.toContain("home:/:index.html");
    await expect(read("about/index.html")).resolves.toContain("about:/about/");
    await expect(read("404.html")).resolves.toContain("missing");
    await expect(read("blog/hello/index.html")).resolves.toContain(
      "post:hello:Hello:blog/hello/index.html",
    );
    await expect(read("blog/world/index.html")).resolves.toContain("post:world:World");
    await expect(read("blog/hello.md")).resolves.toBe("# hello");
    await expect(read("feed.json")).resolves.toBe("[]");
    await expect(fs.stat(path.join(root, "dist", "about", "data", "index.html"))).rejects.toThrow();
    await expect(fs.stat(path.join(root, "dist", "_layout", "index.html"))).rejects.toThrow();
  });

  it("rejects host routes that collide with pages", async () => {
    const root = await createProject();
    await fs.writeFile(
      path.join(root, "src", "host.ts"),
      `export default { routes: [{ path: "/about", render: () => ({ html: "dup" }) }] };`,
    );
    await expect(viteBuild(config(root, { host: "./src/host.ts" }))).rejects.toThrow(
      /conflicts with page/u,
    );
  });

  it("serves pages lazily in dev and follows added, edited, and removed files", async () => {
    (globalThis as { __oxPageRenders?: number }).__oxPageRenders = 0;
    const root = await createProject();
    const pagesDir = path.join(root, "src", "pages");
    const server = await createServer(config(root, { dev: { reloadDebounceMs: 1 } }));
    activeServers.push(server);
    const port = await listen(server);

    expect(await get(port, "/about/")).toMatchObject({
      status: 200,
      text: expect.stringContaining("about:/about/"),
    });
    expect(await get(port, "/blog/hello/")).toMatchObject({ status: 200 });
    expect((globalThis as { __oxPageRenders?: number }).__oxPageRenders).toBe(1);
    expect(await get(port, "/blog/hello.md")).toMatchObject({ status: 200, text: "# hello" });
    expect((await get(port, "/about/data/")).status).toBe(404);

    const contactPath = path.join(pagesDir, "contact.ts");
    await fs.writeFile(contactPath, `export default () => "contact";`);
    server.watcher.emit("add", contactPath);
    await wait(30);
    expect(await get(port, "/contact/")).toMatchObject({
      status: 200,
      text: expect.stringContaining("contact"),
    });

    await fs.writeFile(contactPath, `export default () => "contact v2";`);
    server.watcher.emit("change", contactPath);
    await wait(30);
    expect(await get(port, "/contact/")).toMatchObject({
      status: 200,
      text: expect.stringContaining("contact v2"),
    });

    await fs.rm(contactPath);
    server.watcher.emit("unlink", contactPath);
    await wait(30);
    expect((await get(port, "/contact/")).status).toBe(404);
  });
});

async function createProject(): Promise<string> {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), "ox-custom-host-pages-"));
  tempDirs.push(root);
  await fs.mkdir(path.join(root, "content"), { recursive: true });
  await fs.writeFile(path.join(root, "package.json"), '{"type":"module"}\n');
  for (const [file, source] of Object.entries(PAGES)) {
    const target = path.join(root, "src", "pages", file);
    await fs.mkdir(path.dirname(target), { recursive: true });
    await fs.writeFile(target, `${source.trim()}\n`);
  }
  await fs.writeFile(path.join(root, "src", "main.ts"), "export {};\n");
  return root;
}

function config(root: string, input: Partial<OxContentCustomHostOptions>): InlineConfig {
  return {
    root,
    configFile: false,
    appType: "custom",
    logLevel: "silent",
    plugins: [
      ...oxContentCustomHost({
        pages: { dir: "src/pages", filter: (file) => !file.endsWith("data.ts") },
        oxContent: { srcDir: "content", outDir: "dist", docs: false, search: false },
        ...input,
      }),
    ],
    build: {
      outDir: "dist",
      emptyOutDir: true,
      manifest: true,
      rollupOptions: { input: path.join(root, "src", "main.ts") },
    },
  };
}

async function listen(server: ViteDevServer): Promise<number> {
  const listener = http.createServer(server.middlewares);
  activeListeners.push(listener);
  await new Promise<void>((resolve) => listener.listen(0, "127.0.0.1", resolve));
  return (listener.address() as AddressInfo).port;
}

async function get(port: number, requestPath: string) {
  const response = await fetch(`http://127.0.0.1:${port}${requestPath}`);
  return { status: response.status, text: await response.text() };
}

function wait(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}
