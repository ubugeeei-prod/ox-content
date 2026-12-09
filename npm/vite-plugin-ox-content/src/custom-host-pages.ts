import * as fs from "node:fs/promises";
import * as path from "node:path";
import {
  compareFileRoutes,
  DEFAULT_PAGE_EXTENSIONS,
  type FileRouteLocation,
  fileRoutePattern,
  type ParsedFileRoute,
  parseFileRoute,
  resolveFileRoute,
} from "./custom-host-file-routes";
import { loadHost, loadRoutes } from "./custom-host-loader";
import type {
  OxContentCustomHostPagesOptions,
  OxContentFilePageModule,
  OxContentFilePageRender,
  OxContentFileRouteEntry,
} from "./custom-host-pages-types";
import type {
  OxContentCustomHostDependency,
  OxContentCustomHostModule,
  OxContentCustomHostOptions,
  OxContentCustomHostRenderContext,
  OxContentCustomHostRenderResult,
  OxContentCustomHostRoute,
  OxContentCustomHostRoutesContext,
} from "./custom-host-types";
import {
  canonicalFilePath,
  contentTypeFromHeaders,
  isHtmlContentType,
  normalizeRoutePath,
  withBase,
} from "./custom-host-utils";

type PagesInput = OxContentCustomHostOptions["pages"];

export function resolvePagesOptions(
  pages: PagesInput,
): Required<Omit<OxContentCustomHostPagesOptions, "filter">> &
  Pick<OxContentCustomHostPagesOptions, "filter"> {
  const options = typeof pages === "string" ? { dir: pages } : pages;
  if (!options?.dir) {
    throw new Error("[ox-content] Custom host `pages` needs a directory.");
  }
  return {
    dir: options.dir,
    entries: options.entries ?? "all",
    extensions: options.extensions ?? DEFAULT_PAGE_EXTENSIONS,
    filter: options.filter,
  };
}

/** Route-catalogue dependencies implied by `pages`: adding or removing a page re-plans routes. */
export function pagesRouteDependencies(
  input: Pick<OxContentCustomHostOptions, "pages">,
): OxContentCustomHostDependency[] {
  return input.pages ? [{ path: resolvePagesOptions(input.pages).dir, kind: "directory" }] : [];
}

/** Load the configured host module and merge file-based page routes into it. */
export async function loadCustomHost(
  input: Pick<OxContentCustomHostOptions, "host" | "pages">,
  loadModule: (moduleId: string) => Promise<unknown>,
  root: string,
): Promise<OxContentCustomHostModule> {
  const host = input.host === undefined ? undefined : await loadHost(input.host, loadModule, root);
  if (!input.pages) {
    if (!host) {
      throw new Error("[ox-content] Custom host needs a `host` module or a `pages` directory.");
    }
    return host;
  }
  const pages = resolvePagesOptions(input.pages);
  return {
    ...host,
    routes: async (context) => {
      const [fileRoutes, hostRoutes] = await Promise.all([
        loadFileRoutes(pages, context),
        host ? loadRoutes(host, context) : [],
      ]);
      return mergeRoutes(fileRoutes, hostRoutes);
    },
  };
}

export async function loadFileRoutes(
  pages: OxContentCustomHostPagesOptions,
  context: OxContentCustomHostRoutesContext,
): Promise<OxContentCustomHostRoute[]> {
  const options = resolvePagesOptions(pages);
  const dir = path.resolve(context.root, options.dir);
  const parsed = (await listFiles(dir))
    .filter((file) => options.filter?.(file) ?? true)
    .map((file) => parseFileRoute(file, options))
    .filter((route): route is ParsedFileRoute => route !== undefined)
    .sort(compareFileRoutes);
  assertDistinctPatterns(parsed);

  const expanded = await Promise.all(
    parsed.map(async (route) => {
      const moduleId = canonicalFilePath(path.join(dir, ...route.filePath.split("/")));
      const entries = route.isDynamic
        ? await staticPaths(route, moduleId, context)
        : [{ params: {} }];
      return entries.map((entry) => ({ route, moduleId, entry }));
    }),
  );

  const owners = new Map<string, string>();
  const routes: OxContentCustomHostRoute[] = [];
  for (const { route, moduleId, entry } of expanded.flat()) {
    const location = resolveFileRoute(route, entry.params);
    const key = normalizeRoutePath(location.path);
    const owner = owners.get(key);
    if (owner === route.filePath) {
      throw new Error(
        `[ox-content] Page ${JSON.stringify(route.filePath)} returned ${JSON.stringify(location.path)} twice from getStaticPaths().`,
      );
    }
    if (owner) {
      // A more specific page (static before [param] before [...rest]) owns the URL.
      continue;
    }
    owners.set(key, route.filePath);
    routes.push({
      path: location.path,
      inputPath: moduleId,
      render: (renderContext) => renderPage(renderContext, moduleId, location, entry),
    });
  }
  return routes;
}

function mergeRoutes(
  fileRoutes: readonly OxContentCustomHostRoute[],
  hostRoutes: readonly OxContentCustomHostRoute[],
): OxContentCustomHostRoute[] {
  const filePaths = new Map(fileRoutes.map((route) => [normalizeRoutePath(route.path), route]));
  for (const route of hostRoutes) {
    const page = filePaths.get(normalizeRoutePath(route.path));
    if (page) {
      throw new Error(
        `[ox-content] Custom host route ${JSON.stringify(route.path)} conflicts with page ${JSON.stringify(page.inputPath)}.`,
      );
    }
  }
  return [...fileRoutes, ...hostRoutes];
}

async function staticPaths(
  route: ParsedFileRoute,
  moduleId: string,
  context: OxContentCustomHostRoutesContext,
): Promise<readonly OxContentFileRouteEntry[]> {
  const module = (await context.loadModule(moduleId)) as OxContentFilePageModule;
  if (typeof module.getStaticPaths !== "function") {
    throw new Error(
      `[ox-content] Dynamic page ${JSON.stringify(route.filePath)} must export getStaticPaths().`,
    );
  }
  const entries = await module.getStaticPaths(context);
  if (!Array.isArray(entries)) {
    throw new Error(
      `[ox-content] getStaticPaths() in ${JSON.stringify(route.filePath)} must return an array.`,
    );
  }
  return entries;
}

async function renderPage(
  context: OxContentCustomHostRenderContext,
  moduleId: string,
  location: FileRouteLocation,
  entry: OxContentFileRouteEntry,
): Promise<OxContentCustomHostRenderResult | Response | undefined> {
  // Load on every render so development picks up the current module version.
  const module = (await context.loadModule(moduleId)) as OxContentFilePageModule;
  const render: OxContentFilePageRender | undefined = module.render ?? module.default;
  if (typeof render !== "function") {
    throw new Error(
      `[ox-content] Page ${JSON.stringify(moduleId)} must export render() or a default function.`,
    );
  }
  const params = entry.params;
  const props = entry.props;
  const result = await render(
    {
      ...context,
      pathname: withBase(context.base, location.path),
      outputPath: location.outputPath,
      params,
      props,
    },
    { params, props },
  );
  if (result == null || result instanceof Response) {
    return result ?? undefined;
  }
  if (typeof result === "string") {
    return { html: result, outputPath: location.outputPath };
  }
  const contentType = result.contentType ?? contentTypeFromHeaders(result.headers) ?? "text/html";
  if (result.outputPath || !isHtmlContentType(contentType)) {
    return result;
  }
  return { ...result, outputPath: location.outputPath };
}

function assertDistinctPatterns(routes: readonly ParsedFileRoute[]): void {
  const owners = new Map<string, string>();
  for (const route of routes) {
    const pattern = fileRoutePattern(route);
    const owner = owners.get(pattern);
    if (owner) {
      throw new Error(
        `[ox-content] Pages ${JSON.stringify(owner)} and ${JSON.stringify(route.filePath)} both route to ${JSON.stringify(pattern)}.`,
      );
    }
    owners.set(pattern, route.filePath);
  }
}

async function listFiles(dir: string, prefix = ""): Promise<string[]> {
  let entries: import("node:fs").Dirent[];
  try {
    entries = await fs.readdir(path.join(dir, prefix), { withFileTypes: true });
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT" && !prefix) {
      return [];
    }
    throw error;
  }
  const nested = await Promise.all(
    entries
      .filter((entry) => !entry.name.startsWith("_") && !entry.name.startsWith("."))
      .filter((entry) => entry.name !== "node_modules")
      .map(async (entry) => {
        const relative = prefix ? `${prefix}/${entry.name}` : entry.name;
        if (entry.isDirectory()) {
          return listFiles(dir, relative);
        }
        return entry.isFile() ? [relative] : [];
      }),
  );
  return nested.flat();
}
