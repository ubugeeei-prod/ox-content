import { expect } from "@playwright/test";
import type { Page } from "@playwright/test";
import * as fs from "node:fs/promises";
import * as os from "node:os";
import * as path from "node:path";
import { buildSsg } from "../../src/ssg";
import { resolveOptions } from "../../src/resolve-options";

/** Shared fixture for the code block specs: one page, built through the SSG. */

const LONG =
  "const veryLongLine = someFunction(argumentNumberOne, argumentNumberTwo, argumentNumberThree, argumentNumberFour, argumentNumberFive);";

const PAGE = `# Code

\`\`\`ts:line-numbers=98 {2} [src/very/long/path/to/a/deeply/nested/module/configuration-loader.ts]
import { readFile } from "node:fs/promises";
${LONG}
const short = 1;
\`\`\`

\`\`\`ts
const plain = 1;
const removed = 2; // [!code --]
${LONG} // [!code ++]
const warned = 3; // [!code warning]
\`\`\`

\`\`\`brainfuck
++++++++[>++++[>++>+++>+++>+<<<<-]>+>+>->>+[<]<-]
\`\`\`

\`\`\`diff
-const removed = 2;
+const added = 3;
\`\`\`
`;

export const camel = (id: string) => id.replace(/-([a-z0-9])/g, (_, c: string) => c.toUpperCase());

export async function buildSite(theme: unknown[] | undefined): Promise<string> {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), "ox-code-block-"));
  await fs.mkdir(path.join(root, "content"));
  await fs.writeFile(path.join(root, "content", "index.md"), PAGE);
  const result = await buildSsg(
    resolveOptions({
      srcDir: "content",
      docs: false,
      search: false,
      ogViewer: false,
      highlight: true,
      codeAnnotations: { enabled: true, notation: "both" },
      ssg: { theme: theme as never, readerChrome: { copy: true } },
    }),
    root,
  );
  expect(result.errors).toEqual([]);
  return root;
}

export async function serve(page: Page, origin: string, dist: string) {
  await page.route(`${origin}/**`, async (route) => {
    const pathname = new URL(route.request().url()).pathname;
    try {
      const body = await fs.readFile(path.join(dist, pathname));
      await route.fulfill({
        body,
        contentType: pathname.endsWith(".css")
          ? "text/css"
          : pathname.endsWith(".js")
            ? "text/javascript"
            : "text/html",
      });
    } catch {
      await route.fulfill({ status: 404, body: "not found" });
    }
  });
  await page.route(/^https?:\/\/(?!.*\.code\.test)/, (route) => route.abort());
}

/** Where each marked line's box ends, relative to the frame's inner edge. */
export function markedLineEdges(page: Page, scrolled: boolean) {
  return page.evaluate((scroll) => {
    return [...document.querySelectorAll<HTMLElement>(".content pre.ox-code-block")].flatMap(
      (pre) => {
        pre.scrollLeft = scroll ? pre.scrollWidth : 0;
        const frame = pre.getBoundingClientRect();
        const inner = {
          left: frame.left + pre.clientLeft,
          right: frame.left + pre.clientLeft + pre.clientWidth,
        };
        const marked = pre.querySelectorAll<HTMLElement>(
          ".ox-code-line--highlight, .ox-code-line--add, .ox-code-line--remove, .ox-code-line--warning",
        );
        const edges = [...marked].map((line) => {
          const box = line.getBoundingClientRect();
          return { left: box.left - inner.left, right: box.right - inner.right };
        });
        pre.scrollLeft = 0;
        return edges;
      },
    );
  }, scrolled);
}

/**
 * The lowest contrast any run of code text has against the surface behind it.
 *
 * The unhighlighted block is included, which is where a skin that sets a
 * color on `code` shows: body ink on the code surface.
 */
export function lowestCodeContrast(page: Page): Promise<{ ratio: number; text: string }> {
  return page.evaluate(() => {
    const probe = document.createElement("canvas").getContext("2d", { willReadFrequently: true })!;
    const parse = (color: string) => {
      probe.clearRect(0, 0, 1, 1);
      probe.fillStyle = "#000";
      probe.fillStyle = color;
      probe.fillRect(0, 0, 1, 1);
      const [red, green, blue, alpha] = probe.getImageData(0, 0, 1, 1).data;
      return [red, green, blue, alpha / 255];
    };
    const over = (top: number[], bottom: number[]) => [
      ...[0, 1, 2].map((i) => top[i] * top[3] + bottom[i] * (1 - top[3])),
      1,
    ];
    // A skin may paint the code surface as a gradient; its first
    // opaque stop stands for it.
    const paint = (element: Element) => {
      const style = getComputedStyle(element);
      const color = parse(style.backgroundColor);
      if (color[3] > 0 || style.backgroundImage === "none") return color;
      const stops = style.backgroundImage.match(/rgba?\([^)]*\)|color\([^)]*\)/g) ?? [];
      return stops.map(parse).find((stop) => stop[3] === 1) ?? color;
    };
    const surface = (element: Element) => {
      const layers: number[][] = [];
      for (let node: Element | null = element; node; node = node.parentElement) {
        layers.push(paint(node));
      }
      return layers.reverse().reduce((under, layer) => over(layer, under), [255, 255, 255, 1]);
    };
    const luminance = (color: number[]) => {
      const [red, green, blue] = color.slice(0, 3).map((channel) => {
        const value = channel / 255;
        return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
      });
      return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
    };
    let lowest = { ratio: Number.POSITIVE_INFINITY, text: "" };
    for (const pre of document.querySelectorAll(".content pre")) {
      const walker = document.createTreeWalker(pre, NodeFilter.SHOW_TEXT);
      for (let node = walker.nextNode(); node; node = walker.nextNode()) {
        if (!node.textContent?.trim()) continue;
        const element = node.parentElement!;
        const behind = surface(element);
        const ink = over(parse(getComputedStyle(element).color), behind);
        const [light, dark] = [luminance(ink), luminance(behind)].sort((a, b) => b - a);
        const ratio = (light + 0.05) / (dark + 0.05);
        if (ratio < lowest.ratio) {
          lowest = { ratio, text: node.textContent.trim().slice(0, 24) };
        }
      }
    }
    return lowest;
  });
}
