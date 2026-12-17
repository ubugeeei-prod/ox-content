import * as path from "node:path";
import { mountEditor } from "./editor-client";
import { shouldPublishMarkdownSource } from "./markdown-source";
import type { ResolvedOptions } from "./types";

/** Editable pages contain the published source even if .md companions are off. */
export function injectPageEditor(
  html: string,
  options: ResolvedOptions,
  srcDir: string,
  inputPath: string,
  source: string | undefined,
  frontmatter: Record<string, unknown>,
): string {
  const { wysiwyg, pullRequest } = options.ssg;
  if (
    (!wysiwyg && !pullRequest) ||
    source == null ||
    !shouldPublishMarkdownSource(frontmatter, options.publishState)
  )
    return html;
  const file = path.relative(srcDir, inputPath).split(path.sep).join("/");
  if (!file || file.startsWith("../") || path.isAbsolute(file)) return html;
  const args = JSON.stringify([source, file, !!wysiwyg, pullRequest?.endpoint ?? ""])
    .replaceAll("<", "\\u003c")
    .replaceAll(">", "\\u003e")
    .replaceAll("&", "\\u0026");
  const script =
    "<script data-ox-editor>(" + mountEditor.toString() + ")(..." + args + ")</script>";
  const end = html.toLowerCase().lastIndexOf("</body>");
  return end < 0 ? html + script : html.slice(0, end) + script + html.slice(end);
}
