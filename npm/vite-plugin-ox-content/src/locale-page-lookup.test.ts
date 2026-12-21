import { describe, expect, it } from "vite-plus/test";
import { localizeHref } from "./locale-nav";
import { localePageRefs, sharedPageLookup } from "./locale-page-lookup";
import { buildLocalePaths } from "./locale-switcher";

const locales = [
  { code: "en", name: "English" },
  { code: "ja", name: "日本語" },
];

describe("shared page lookups", () => {
  it("reuses refs and lookups per array", () => {
    const results = [{ routePaths: { urlPath: "getting-started", href: "/docs/a/" } }];
    const refs = localePageRefs(results);
    expect(localePageRefs(results)).toBe(refs);
    expect(refs).toEqual([{ path: "getting-started", href: "/docs/a/" }]);
    expect(sharedPageLookup(refs)).toBe(sharedPageLookup(refs));
  });

  it("rebuilds refs when the result array grows", () => {
    const results = [{ routePaths: { urlPath: "getting-started", href: "/docs/a/" } }];
    const refs = localePageRefs(results);
    results.push({ routePaths: { urlPath: "ja/getting-started", href: "/docs/ja/a/" } });
    const grown = localePageRefs(results);
    expect(grown).not.toBe(refs);
    expect(grown).toHaveLength(2);
  });

  it("sees pages added after a lookup was cached", () => {
    const growing = [{ path: "getting-started", href: "/docs/getting-started/" }];
    const options = {
      locale: "ja",
      locales,
      defaultLocale: "en",
      hideDefaultLocale: true,
      pages: growing,
      base: "/docs/",
    };
    expect(localizeHref("/docs/getting-started/", options)).toBe("/docs/getting-started/");

    growing.push({ path: "ja/getting-started", href: "/docs/ja/getting-started/" });
    expect(localizeHref("/docs/getting-started/", options)).toBe("/docs/ja/getting-started/");
  });

  it("keeps the locale switcher in step with a growing page list", () => {
    const growing = [{ path: "guide", href: "/docs/guide/" }];
    const switcher = () =>
      buildLocalePaths({
        currentPath: "guide",
        locales,
        defaultLocale: "en",
        hideDefaultLocale: true,
        pages: growing,
        base: "/docs/",
      }).find((entry) => entry.code === "ja")?.href;
    const before = switcher();

    growing.push({ path: "ja/guide", href: "/docs/ja/guide/" });
    expect(switcher()).toBe("/docs/ja/guide/");
    expect(before).not.toBe("/docs/ja/guide/");
  });
});
