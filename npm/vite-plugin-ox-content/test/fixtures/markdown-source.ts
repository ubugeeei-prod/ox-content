import * as fs from "node:fs/promises";
import * as os from "node:os";
import * as path from "node:path";
import { afterEach } from "vite-plus/test";
import type { createDevServerMiddleware } from "../../src/dev-server";
import { resolveMarkdownSourceOptions } from "../../src/markdown-source";
import type { resolvePublishStateOptions } from "../../src/publish-state";
import type { ThemeComponent } from "../../src/theme-renderer";
import { createDocsResolvedOptions } from "./docs-fixture";

const tempDirs: string[] = [];

afterEach(async () => {
  await Promise.all(tempDirs.splice(0).map((dir) => fs.rm(dir, { recursive: true, force: true })));
});

export async function makeSite(files: Record<string, string>): Promise<string> {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), "ox-content-md-source-"));
  tempDirs.push(root);
  for (const [name, source] of Object.entries(files)) {
    const full = path.join(root, "content", name);
    await fs.mkdir(path.dirname(full), { recursive: true });
    await fs.writeFile(full, source);
  }
  return root;
}

export function ssgOptions(
  input: {
    markdownSource?: boolean | { alternate?: boolean; copy?: boolean; accept?: boolean };
    publishState?: ReturnType<typeof resolvePublishStateOptions>;
    permalinks?: { enabled: boolean };
    base?: string;
    ssgExtension?: string;
    render?: ThemeComponent;
    themed?: boolean;
  } = {},
) {
  const base = createDocsResolvedOptions();
  return createDocsResolvedOptions({
    base: input.base ?? "/",
    permalinks: input.permalinks ?? { enabled: false },
    publishState: input.publishState,
    ssg: {
      ...base.ssg,
      bare: input.themed || input.render ? false : true,
      extension: input.ssgExtension ?? ".html",
      markdownSource: resolveMarkdownSourceOptions(input.markdownSource),
      ...(input.render ? { render: input.render } : {}),
    },
  });
}

export function relativeNames(files: string[], root: string): string[] {
  return files.map((file) => path.relative(root, file));
}

export function dispatch(
  middleware: ReturnType<typeof createDevServerMiddleware>,
  url: string,
  accept = "*/*",
  method = "GET",
): Promise<{ status: number; vary?: string; type?: string; body: string }> {
  return new Promise((resolve, reject) => {
    const headers: Record<string, string> = {};
    const res = {
      statusCode: 200,
      setHeader(name: string, value: string) {
        headers[name.toLowerCase()] = value;
      },
      appendHeader(name: string, value: string) {
        headers[name.toLowerCase()] = value;
      },
      end(body?: string) {
        resolve({
          status: this.statusCode,
          vary: headers.vary,
          type: headers["content-type"],
          body: body?.toString() ?? "",
        });
      },
    };
    middleware({ url, method, headers: { accept } } as never, res as never, () =>
      reject(new Error(`next() called for ${url}`)),
    );
  });
}
