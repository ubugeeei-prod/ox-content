import { expect, test } from "@playwright/test";
import type { Page } from "@playwright/test";
import * as fs from "node:fs/promises";
import * as os from "node:os";
import * as path from "node:path";
import { buildSsg } from "../../src/ssg";
import { resolveOptions } from "../../src/resolve-options";
import { tokyoNight } from "../../../theme-color/tokyo-night/src/index";

// Every published skin, rendered through the real SSG build at phone width.
const SKINS = [
  "analog-film",
  "atlas",
  "aurora",
  "bauhaus",
  "blueprint",
  "blur-glass",
  "brutalist",
  "clay",
  "editorial",
  "fabric",
  "fluid",
  "holo",
  "kiosk",
  "leather",
  "ledger",
  "liquid-glass",
  "manuscript",
  "neon",
  "noir",
  "paper",
  "pixel",
  "receipt",
  "risograph",
  "swiss",
  "terminal",
  "voltage",
  "zine",
];

const LANDING = `---
layout: entry
hero:
  name: Ox Content
  text: All-in-one Markdown toolchain
  actions:
    - theme: brand
      text: Get Started
      link: /guide.md
    - theme: alt
      text: View on GitHub
      link: https://github.com/ubugeeei-prod/ox-content
    - theme: alt
      text: Sponsor
      link: https://github.com/sponsors/ubugeeei
---
`;

const GUIDE = `# Getting Started with an Unusually Long Page Title

Read the \`resolveConfigurationFromEnvironmentVariables\` helper and https://example.com/a/really/long/url/that/does/not/wrap.

| Option | Type | Description |
| --- | --- | --- |
| \`srcDir\` | \`string\` | Directory with Markdown sources to compile |

1. First
2. Second

${"Reading content.\n\n".repeat(20)}`;

const camel = (id: string) => id.replace(/-([a-z0-9])/g, (_, c: string) => c.toUpperCase());

async function serve(page: Page, origin: string, dist: string) {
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
  await page.route(/^https?:\/\/(?!.*\.skin\.test)/, (route) => route.abort());
}

test.describe("theme skins on a phone", () => {
  test.describe.configure({ mode: "parallel" });
  test.use({ hasTouch: true, isMobile: true });

  for (const id of SKINS) {
    test(`${id} keeps phone chrome usable`, async ({ page }) => {
      const root = await fs.mkdtemp(path.join(os.tmpdir(), `ox-skin-phone-${id}-`));
      try {
        await fs.mkdir(path.join(root, "content"));
        await fs.writeFile(path.join(root, "content", "index.md"), LANDING);
        await fs.writeFile(path.join(root, "content", "guide.md"), GUIDE);
        const mod = await import(`../../../theme/${id}/src/index.ts`);
        const result = await buildSsg(
          resolveOptions({
            srcDir: "content",
            docs: false,
            search: true,
            ogViewer: false,
            ssg: { theme: [mod[camel(id)], tokyoNight] },
          }),
          root,
        );
        expect(result.errors).toEqual([]);
        const origin = `http://${id}.skin.test`;
        await serve(page, origin, path.join(root, "dist"));
        await page.emulateMedia({ reducedMotion: "reduce", colorScheme: "light" });

        for (const width of [320, 390]) {
          await page.setViewportSize({ width, height: 844 });
          for (const route of ["/index.html", "/guide/index.html"]) {
            await page.goto(`${origin}${route}`);
            expect(
              await page.evaluate(() => document.documentElement.scrollWidth),
              `${route} at ${width}px`,
            ).toBeLessThanOrEqual(width);
          }
        }

        await page.setViewportSize({ width: 390, height: 844 });
        await page.goto(`${origin}/index.html`);
        // Each hero action label stays on one line.
        const lineCounts = await page.locator(".hero-action").evaluateAll((actions) =>
          actions.map((action) => {
            const range = document.createRange();
            range.selectNodeContents(action);
            const tops = new Set([...range.getClientRects()].map((rect) => Math.round(rect.top)));
            return tops.size;
          }),
        );
        expect(lineCounts.length).toBe(3);
        for (const count of lineCounts) expect(count).toBe(1);

        await page.goto(`${origin}/guide/index.html`);
        const footer = page.locator(".mobile-footer");
        await expect(footer.getByRole("button", { name: "Search", exact: true })).toBeVisible();
        const menu = footer.getByRole("button", { name: "Menu", exact: true });
        if (id === "receipt") {
          // The index is printed inline above the article instead of a sheet.
          await expect(menu).toBeHidden();
          await expect(page.locator(".sidebar .nav-link").first()).toBeVisible();
          return;
        }
        await menu.tap();
        const sheet = await page.evaluate(() => {
          const sidebar = document.querySelector(".sidebar")!;
          const header = document.querySelector(".header")!;
          const probe = document.createElement("canvas").getContext("2d")!;
          const style = getComputedStyle(sidebar);
          probe.fillStyle = "#000";
          probe.fillRect(0, 0, 1, 1);
          probe.fillStyle = style.backgroundColor;
          probe.fillRect(0, 0, 1, 1);
          const black = probe.getImageData(0, 0, 1, 1).data.join(",");
          probe.fillStyle = "#fff";
          probe.fillRect(0, 0, 1, 1);
          probe.fillStyle = style.backgroundColor;
          probe.fillRect(0, 0, 1, 1);
          const white = probe.getImageData(0, 0, 1, 1).data.join(",");
          return {
            top: sidebar.getBoundingClientRect().top,
            headerBottom: header.getBoundingClientRect().bottom,
            // An opaque fill paints the same over black and over white.
            opaque: black === white,
            image: style.backgroundImage,
          };
        });
        expect(sheet.top).toBeGreaterThanOrEqual(sheet.headerBottom - 1);
        expect(sheet.opaque, sheet.image).toBe(true);
        expect(sheet.image).toContain("linear-gradient");
      } finally {
        await fs.rm(root, { recursive: true, force: true });
      }
    });
  }
});
