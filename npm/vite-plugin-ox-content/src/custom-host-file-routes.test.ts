import { describe, expect, it } from "vite-plus/test";
import {
  compareFileRoutes,
  DEFAULT_PAGE_EXTENSIONS,
  fileRoutePattern,
  type FileRouteParseOptions,
  parseFileRoute,
  resolveFileRoute,
} from "./custom-host-file-routes";

const all: FileRouteParseOptions = { extensions: DEFAULT_PAGE_EXTENSIONS, entries: "all" };
const indexOnly: FileRouteParseOptions = { ...all, entries: "index" };

function locate(file: string, params: Record<string, string> = {}, options = all) {
  const route = parseFileRoute(file, options);
  if (!route) {
    throw new Error(`${file} is not a page`);
  }
  return resolveFileRoute(route, params);
}

describe("parseFileRoute", () => {
  it("maps static files and directories to directory URLs", () => {
    expect(locate("index.ts")).toEqual({ path: "/", outputPath: "index.html" });
    expect(locate("about.ts")).toEqual({ path: "/about/", outputPath: "about/index.html" });
    expect(locate("about/index.mts")).toEqual({ path: "/about/", outputPath: "about/index.html" });
    expect(locate("docs/guide/index.js")).toEqual({
      path: "/docs/guide/",
      outputPath: "docs/guide/index.html",
    });
  });

  it("keeps secondary extensions as file URLs", () => {
    expect(locate("404.html.ts")).toEqual({ path: "/404.html", outputPath: "404.html" });
    expect(locate("404.html/index.ts")).toEqual({ path: "/404.html", outputPath: "404.html" });
    expect(locate("feed.xml.ts")).toEqual({ path: "/feed.xml", outputPath: "feed.xml" });
    expect(parseFileRoute("feed.xml.ts", all)?.extension).toBe(".xml");
  });

  it("interpolates dynamic segments", () => {
    expect(locate("blog/[slug]/index.ts", { slug: "hello" })).toEqual({
      path: "/blog/hello/",
      outputPath: "blog/hello/index.html",
    });
    expect(locate("blog/[slug].md.ts", { slug: "hello" })).toEqual({
      path: "/blog/hello.md",
      outputPath: "blog/hello.md",
    });
    expect(locate("tags/tag-[name].ts", { name: "a b" })).toEqual({
      path: "/tags/tag-a%20b/",
      outputPath: "tags/tag-a b/index.html",
    });
    // A dot in a param value does not turn a page into a file URL.
    expect(locate("releases/[version].ts", { version: "v1.2" })).toEqual({
      path: "/releases/v1.2/",
      outputPath: "releases/v1.2/index.html",
    });
  });

  it("expands catch-all segments, including the empty match", () => {
    expect(locate("docs/[...rest].ts", { rest: "a/b" })).toEqual({
      path: "/docs/a/b/",
      outputPath: "docs/a/b/index.html",
    });
    expect(locate("docs/[...rest].ts", { rest: "" })).toEqual({
      path: "/docs/",
      outputPath: "docs/index.html",
    });
    expect(locate("[...rest].ts", {})).toEqual({ path: "/", outputPath: "index.html" });
  });

  it("ignores colocated and private files", () => {
    for (const file of [
      "_layout.ts",
      "blog/_data/posts.ts",
      ".hidden.ts",
      "about/Page.svelte",
      "about/style.css",
      "env.d.ts",
      "about/index.test.ts",
      "about/index.spec.mjs",
    ]) {
      expect(parseFileRoute(file, all), file).toBeUndefined();
    }
    expect(parseFileRoute("about/data.ts", indexOnly)).toBeUndefined();
    expect(parseFileRoute("about/index.ts", indexOnly)?.filePath).toBe("about/index.ts");
  });

  it("rejects malformed routes and params", () => {
    expect(() => parseFileRoute("[...rest]/edit.ts", all)).toThrow(/\[\.\.\.rest\]/u);
    expect(() => parseFileRoute("[a]/[a].ts", all)).toThrow(/repeats/u);
    expect(() => parseFileRoute("[bad name].ts", all)).toThrow(/invalid route parameter/u);
    expect(() => parseFileRoute("a]b.ts", all)).toThrow(/invalid segment/u);
    expect(() => locate("blog/[slug].ts", {})).toThrow(/slug/u);
    expect(() => locate("blog/[slug].ts", { slug: "a/b" })).toThrow(/slug/u);
    expect(() => locate("blog/[slug].ts", { slug: ".." })).toThrow(/slug/u);
    expect(() => locate("docs/[...rest].ts", { rest: "a/../b" })).toThrow(/rest/u);
  });
});

describe("compareFileRoutes", () => {
  it("orders static before params before catch-all", () => {
    const files = [
      "[...rest].ts",
      "blog/[slug].ts",
      "blog/post-[id].ts",
      "blog/index.ts",
      "blog/featured.ts",
      "index.ts",
    ];
    const sorted = files
      .map((file) => parseFileRoute(file, all)!)
      .sort(compareFileRoutes)
      .map((route) => route.filePath);
    expect(sorted).toEqual([
      "index.ts",
      "blog/index.ts",
      "blog/featured.ts",
      "blog/post-[id].ts",
      "blog/[slug].ts",
      "[...rest].ts",
    ]);
  });

  it("gives files that claim the same URL the same pattern", () => {
    const pattern = (file: string) => fileRoutePattern(parseFileRoute(file, all)!);
    expect(pattern("about.ts")).toBe(pattern("about/index.ts"));
    expect(pattern("blog/[slug].ts")).toBe(pattern("blog/[id]/index.ts"));
    expect(pattern("blog/[slug].md.ts")).not.toBe(pattern("blog/[slug].ts"));
  });
});
