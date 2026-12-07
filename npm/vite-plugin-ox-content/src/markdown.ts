import * as path from "path";
import { hasComponentScript } from "./component-script";

export const DEFAULT_MARKDOWN_EXTENSIONS = [".md", ".markdown", ".mdx"] as const;

export function normalizeMarkdownExtensions(extensions?: readonly string[]): string[] {
  const values = extensions?.length ? extensions : DEFAULT_MARKDOWN_EXTENSIONS;
  const seen = new Set<string>();
  const normalized: string[] = [];

  for (const extension of values) {
    const value = extension.startsWith(".") ? extension : `.${extension}`;
    const key = value.toLowerCase();
    if (!seen.has(key)) {
      seen.add(key);
      normalized.push(value);
    }
  }

  return normalized;
}

export function isMarkdownFilePath(
  filePath: string,
  extensions: readonly string[] = DEFAULT_MARKDOWN_EXTENSIONS,
): boolean {
  const pathname = filePath.split("?")[0].split("#")[0].toLowerCase();
  return extensions.some((extension) => pathname.endsWith(extension.toLowerCase()));
}

/**
 * Returns true when a module id is a Markdown source that ox-content should compile.
 * An id with a query (`?raw`, `?url`, `?inline`, ...) is a different module owned by
 * whichever plugin added the query, so it is left alone.
 */
export function isMarkdownModuleId(
  id: string,
  extensions: readonly string[] = DEFAULT_MARKDOWN_EXTENSIONS,
): boolean {
  return !id.includes("?") && isMarkdownFilePath(id, extensions);
}

/** Returns true when a resource id points at an MDX source file. */
export function isMdxFilePath(filePath: string): boolean {
  const pathname = filePath.split("?")[0].split("#")[0];
  return pathname.toLowerCase().endsWith(".mdx");
}

/**
 * Explicit configuration wins; otherwise MDX follows the source extension, and
 * a `.md` page also opts in by declaring its components in a `<script>` block.
 * Pass the source to allow that opt-in.
 */
export function resolveMdxForFilePath(
  filePath: string,
  configured?: boolean,
  source?: string,
): boolean {
  return (
    configured ?? (isMdxFilePath(filePath) || (source !== undefined && hasComponentScript(source)))
  );
}

export function stripMarkdownExtension(
  filePath: string,
  extensions: readonly string[] = DEFAULT_MARKDOWN_EXTENSIONS,
): string {
  const match = [...extensions]
    .sort((left, right) => right.length - left.length)
    .find((extension) => filePath.toLowerCase().endsWith(extension.toLowerCase()));

  return match ? filePath.slice(0, -match.length) : filePath;
}

export function markdownGlobPattern(srcDir: string, extensions: readonly string[]): string {
  const suffixes = extensions.map((extension) => extension.replace(/^\./, ""));
  if (suffixes.length === 1) {
    return path.join(srcDir, `**/*.${suffixes[0]}`);
  }
  return path.join(srcDir, `**/*.{${suffixes.join(",")}}`);
}
