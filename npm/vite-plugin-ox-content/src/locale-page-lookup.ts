/**
 * Page lookups shared across the pages of one SSG build.
 *
 * Every rendered page asks for a lookup over all pages, several times (sidebar,
 * each header nav level, home link, locale switcher). Rebuilding it each time
 * made SSG of an i18n site quadratic in its page count, so lookups are cached
 * per `pages` array. The stored length guards against an array that grew after
 * it was cached; page arrays are not otherwise edited once rendering starts.
 */

import type { LocalePageRef } from "./locale-nav";
import { normalizeLocalePath } from "./locale-switcher";

const pageLookupCache = new WeakMap<
  readonly LocalePageRef[],
  { length: number; lookup: Map<string, LocalePageRef> }
>();

/** @internal Normalized path (and alias) → page, built once per `pages` array. */
export function sharedPageLookup(pages: readonly LocalePageRef[]): Map<string, LocalePageRef> {
  const cached = pageLookupCache.get(pages);
  if (cached?.length === pages.length) {
    return cached.lookup;
  }
  const lookup = new Map<string, LocalePageRef>();
  for (const page of pages) {
    lookup.set(normalizeLocalePath(page.path), page);
    for (const alias of page.aliases ?? []) {
      const key = normalizeLocalePath(alias);
      if (!lookup.has(key)) {
        lookup.set(key, page);
      }
    }
  }
  pageLookupCache.set(pages, { length: pages.length, lookup });
  return lookup;
}

interface RoutedPage {
  routePaths: { urlPath: string; href: string };
}

const pageRefsCache = new WeakMap<
  readonly RoutedPage[],
  { length: number; refs: readonly LocalePageRef[] }
>();

/**
 * @internal Locale page refs for a build's page results. Returns the same
 * array for the same results, so lookups keyed on it are built once per build
 * rather than once per rendered page.
 */
export function localePageRefs(results: readonly RoutedPage[]): readonly LocalePageRef[] {
  const cached = pageRefsCache.get(results);
  if (cached?.length === results.length) {
    return cached.refs;
  }
  const refs = results.map((result) => ({
    path: result.routePaths.urlPath,
    href: result.routePaths.href,
  }));
  pageRefsCache.set(results, { length: results.length, refs });
  return refs;
}
