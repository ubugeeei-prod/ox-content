import * as path from "node:path";

export type FileRouteSegment =
  | { kind: "static"; value: string }
  | { kind: "param"; name: string; prefix: string; suffix: string }
  | { kind: "rest"; name: string };

export interface ParsedFileRoute {
  /** Page entry path relative to the pages directory, with `/` separators. */
  filePath: string;
  segments: readonly FileRouteSegment[];
  /** Secondary extension kept in the URL, such as `.html`, `.md`, or `.xml`. */
  extension?: string;
  isDynamic: boolean;
}

export interface FileRouteParseOptions {
  /** Script extensions that mark page entries. */
  extensions: readonly string[];
  /** `"all"` treats every script file as a page; `"index"` only `index.*` files. */
  entries: "all" | "index";
}

export const DEFAULT_PAGE_EXTENSIONS = [".ts", ".mts", ".js", ".mjs"] as const;

const PARAM_NAME_RE = /^[A-Za-z_$][\w$-]*$/u;
const IGNORED_FILE_RE = /\.(?:d|test|spec)\.[^.]+$/u;

/**
 * Parse a page entry path relative to the pages directory. Returns `undefined`
 * for colocated files that are not page entries.
 */
export function parseFileRoute(
  filePath: string,
  options: FileRouteParseOptions,
): ParsedFileRoute | undefined {
  const normalized = filePath.split(path.sep).join("/").replace(/^\/+/u, "");
  const parts = normalized.split("/");
  if (parts.some((part) => part.startsWith("_") || part.startsWith("."))) {
    return undefined;
  }
  const fileName = parts.pop() ?? "";
  const extension = options.extensions.find((candidate) => fileName.endsWith(candidate));
  if (!extension || IGNORED_FILE_RE.test(fileName)) {
    return undefined;
  }
  const stem = fileName.slice(0, -extension.length);
  if (stem === "index") {
    // `about/index.ts` routes like `about.ts`.
  } else if (options.entries === "index" || !stem) {
    return undefined;
  } else {
    parts.push(stem);
  }

  const segments = parts.map((part) => parseSegment(part, normalized));
  const restIndex = segments.findIndex((segment) => segment.kind === "rest");
  if (restIndex !== -1 && restIndex !== segments.length - 1) {
    throw new Error(
      `[ox-content] Page ${JSON.stringify(normalized)} must end with its [...rest] segment.`,
    );
  }
  const names = segments.flatMap((segment) => (segment.kind === "static" ? [] : [segment.name]));
  if (new Set(names).size !== names.length) {
    throw new Error(`[ox-content] Page ${JSON.stringify(normalized)} repeats a route parameter.`);
  }
  const last = segments.at(-1);
  const lastText = last?.kind === "static" ? last.value : last?.kind === "param" ? last.suffix : "";
  // Prefix a stem so a bare param suffix such as `.md` still reads as an extension.
  const secondary = path.posix.extname(`x${lastText}`);
  return {
    filePath: normalized,
    segments,
    extension: secondary || undefined,
    isDynamic: names.length > 0,
  };
}

function parseSegment(part: string, filePath: string): FileRouteSegment {
  const rest = /^\[\.\.\.([^\]]+)\]$/u.exec(part);
  if (rest) {
    return { kind: "rest", name: validName(rest[1], filePath) };
  }
  const open = part.indexOf("[");
  if (open === -1) {
    if (part.includes("]")) {
      throw invalidSegment(part, filePath);
    }
    return { kind: "static", value: part };
  }
  const close = part.indexOf("]", open);
  const prefix = part.slice(0, open);
  const suffix = part.slice(close + 1);
  if (close === -1 || /[[\]]/u.test(prefix) || /[[\]]/u.test(suffix)) {
    throw invalidSegment(part, filePath);
  }
  return { kind: "param", name: validName(part.slice(open + 1, close), filePath), prefix, suffix };
}

function validName(name: string, filePath: string): string {
  if (!PARAM_NAME_RE.test(name)) {
    throw new Error(
      `[ox-content] Page ${JSON.stringify(filePath)} has an invalid route parameter ${JSON.stringify(name)}.`,
    );
  }
  return name;
}

function invalidSegment(part: string, filePath: string): Error {
  return new Error(
    `[ox-content] Page ${JSON.stringify(filePath)} has an invalid segment ${JSON.stringify(part)}.`,
  );
}

/** Order routes from most to least specific: static, then `[param]`, then `[...rest]`. */
export function compareFileRoutes(a: ParsedFileRoute, b: ParsedFileRoute): number {
  const length = Math.max(a.segments.length, b.segments.length);
  for (let index = 0; index < length; index += 1) {
    const left = a.segments[index];
    const right = b.segments[index];
    if (!left || !right) {
      // A rest segment may match nothing, so the shorter route is more specific.
      return left ? 1 : -1;
    }
    const rank = segmentRank(left) - segmentRank(right);
    if (rank !== 0) {
      return rank;
    }
  }
  return a.filePath < b.filePath ? -1 : a.filePath > b.filePath ? 1 : 0;
}

function segmentRank(segment: FileRouteSegment): number {
  if (segment.kind === "static") {
    return 0;
  }
  if (segment.kind === "rest") {
    return 3;
  }
  return segment.prefix || segment.suffix ? 1 : 2;
}

/** Route pattern used to detect two page files claiming the same URL shape. */
export function fileRoutePattern(route: ParsedFileRoute): string {
  return `/${route.segments
    .map((segment) =>
      segment.kind === "static"
        ? segment.value
        : segment.kind === "rest"
          ? "*"
          : `${segment.prefix}:${segment.suffix}`,
    )
    .join("/")}`;
}

export interface FileRouteLocation {
  /** URL path relative to the site base, percent-encoded, e.g. `/blog/a%20b/`. */
  path: string;
  /** Decoded output path relative to `outDir`, e.g. `blog/a b/index.html`. */
  outputPath: string;
}

/** Interpolate params into a parsed route. */
export function resolveFileRoute(
  route: ParsedFileRoute,
  params: Readonly<Record<string, string | undefined>>,
): FileRouteLocation {
  const decoded: string[] = [];
  for (const segment of route.segments) {
    if (segment.kind === "static") {
      decoded.push(segment.value);
    } else if (segment.kind === "param") {
      const value = params[segment.name];
      assertParam(route, segment.name, value, false);
      decoded.push(`${segment.prefix}${value}${segment.suffix}`);
    } else {
      const value = params[segment.name] ?? "";
      assertParam(route, segment.name, value, true);
      decoded.push(...value.split("/").filter(Boolean));
    }
  }
  const joined = decoded.join("/");
  const encoded = decoded.map(encodeURIComponent).join("/");
  if (!joined) {
    return { path: "/", outputPath: "index.html" };
  }
  // The file name decides the output shape, never a param value such as `v1.2`.
  return route.extension
    ? { path: `/${encoded}`, outputPath: joined }
    : { path: `/${encoded}/`, outputPath: `${joined}/index.html` };
}

function assertParam(
  route: ParsedFileRoute,
  name: string,
  value: string | undefined,
  rest: boolean,
): asserts value is string {
  const parts = typeof value === "string" ? value.split("/") : [];
  const valid =
    typeof value === "string" &&
    (rest || (value.length > 0 && parts.length === 1)) &&
    !parts.some((part) => part === "." || part === ".." || part.includes("\\"));
  if (!valid) {
    throw new Error(
      `[ox-content] Page ${JSON.stringify(route.filePath)} got an invalid value for param ${JSON.stringify(name)}: ${JSON.stringify(value)}.`,
    );
  }
}
