import { afterEach, describe, expect, it, vi } from "vite-plus/test";
import { createDocsResolvedOptions } from "../test/fixtures/docs-fixture";
import { resolveSsgOptions } from "./ssg-options";
import { injectPageEditor } from "./page-editor";
import { createGitHubPullRequestHandler } from "./github-pr";
import * as fs from "node:fs/promises";
import * as os from "node:os";
import * as path from "node:path";
import { buildSsg } from "./ssg";
import { createOxContentRouter } from "./router";

afterEach(() => vi.unstubAllGlobals());

describe("page editor", () => {
  it("allows independent opt-ins and excludes unpublished source", () => {
    const options = createDocsResolvedOptions();
    const render = (metadata = {}) =>
      injectPageEditor(
        "<body></body>",
        options,
        "content",
        "content/x.md",
        "</script>secret",
        metadata,
      );
    expect(render()).not.toContain("secret");
    options.ssg = resolveSsgOptions({ wysiwyg: true });
    expect(options.ssg.markdownSource?.enabled).toBe(false);
    expect(render()).toContain("data-ox-editor");
    expect(render()).not.toContain("</script>secret");
    expect(render({ unlisted: true })).not.toContain("secret");
    expect(render({ draft: true })).not.toContain("secret");
    options.ssg = resolveSsgOptions({ pullRequest: { endpoint: "/pr" } });
    expect(render()).toContain('"x.md",false,"/pr"');
    expect(() => resolveSsgOptions({ pullRequest: { endpoint: "//other.com" } })).toThrow();
  });
  it("supports editor + GitHub edit link in SSG and Fetch with companions off", async () => {
    const root = await fs.mkdtemp(path.join(os.tmpdir(), "ox-editor-"));
    try {
      await fs.mkdir(path.join(root, "content"));
      await fs.writeFile(path.join(root, "content/guide.md"), "# Guide");
      const options = createDocsResolvedOptions();
      options.ssg = resolveSsgOptions({ wysiwyg: true });
      options.editThisPage = {
        enabled: true,
        branch: "main",
        label: "Edit on GitHub",
        repoUrl: "https://github.com/org/docs",
        rootDir: "content",
      };
      const build = await buildSsg(options, root);
      expect(build.errors).toEqual([]);
      expect(build.files.some((f) => f.endsWith(".md"))).toBe(false);
      const response = await createOxContentRouter(options, root).fetch(
        new Request("https://docs.test/guide"),
      );
      for (const html of [
        await response?.text(),
        await fs.readFile(path.join(root, "dist/guide/index.html"), "utf8"),
      ]) {
        expect(html).toContain("data-ox-editor");
        expect(html).toContain("github.com/org/docs/edit/main/content/guide.md");
      }
    } finally {
      await fs.rm(root, { force: true, recursive: true });
    }
  });
});

describe("GitHub PR handler", () => {
  const origin = "https://docs.test";
  const handler = createGitHubPullRequestHandler({
    origin,
    repository: "org/site",
    files: new Map([["guide.md", "content/guide.md"]]),
    authenticate: async (req) =>
      req.headers.has("cookie") ? { token: "test", forkOwner: "writer" } : null,
  });
  const request = (file = "guide.md", original = "old", from = origin, auth = true) =>
    new Request(origin + "/pr", {
      method: "POST",
      headers: {
        Origin: from,
        "Content-Type": "application/json",
        ...(auth ? { Cookie: "session=test" } : {}),
      },
      body: JSON.stringify({ file, original, markdown: "new" }),
    });
  it("checks session, origin, published file and stale source before writes", async () => {
    const api = vi.fn(async () =>
      Response.json({ sha: "sha", encoding: "base64", type: "file", content: "b2xk" }),
    );
    vi.stubGlobal("fetch", api);
    expect((await handler(request("../secret.md"))).status).toBe(403);
    expect((await handler(request("guide.md", "old", "https://other.test"))).status).toBe(403);
    expect((await handler(request("guide.md", "old", origin, false))).status).toBe(401);
    expect(api).not.toHaveBeenCalled();
    expect((await handler(request("guide.md", "stale"))).status).toBe(409);
    expect(api).toHaveBeenCalledTimes(2);
  });
  it("pins the base, commits to a fork and opens a conventional draft", async () => {
    const calls: { url: string; method: string; body: Record<string, string> }[] = [];
    vi.stubGlobal("fetch", async (url: string, init: RequestInit) => {
      calls.push({ url, method: init.method!, body: JSON.parse(String(init.body ?? "{}")) });
      return Response.json({
        sha: "base",
        type: "file",
        encoding: "base64",
        content: "b2xk",
        html_url: "https://github.com/org/site/pull/42",
      });
    });
    expect((await handler(request())).status).toBe(201);
    expect(calls.map((c) => c.method)).toEqual(["GET", "GET", "POST", "PUT", "POST"]);
    expect(calls[1].url).toContain("content/guide.md?ref=base");
    expect(calls[2].url).toContain("writer/site/git/refs");
    expect(calls[2].body.sha).toBe("base");
    expect(calls[3].body.content).toBe("bmV3");
    expect(calls[4].body).toMatchObject({
      base: "main",
      draft: true,
      title: "docs: update content/guide.md",
      head: "writer:" + calls[3].body.branch,
    });
  });
});
