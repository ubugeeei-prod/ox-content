import { expect, test } from "@playwright/test";
import * as fs from "node:fs/promises";
import * as os from "node:os";
import * as path from "node:path";
import { buildSsg } from "../../src/ssg";
import { resolveOptions } from "../../src/resolve-options";
import { docsPalette } from "../../../../docs/theme/palette";
import { docsSkinCss } from "../../../../docs/theme/skin";

const origin = "http://docs-mobile.test";
let root: string;

test.beforeAll(async () => {
  root = await fs.mkdtemp(path.join(os.tmpdir(), "ox-docs-mobile-"));
  await fs.mkdir(path.join(root, "content"));
  await fs.writeFile(
    path.join(root, "content", "index.md"),
    `---
layout: entry
hero:
  text: Documentation
  actions:
    - text: GitHub
      link: https://github.com/ubugeeei-prod/ox-content
      theme: alt
features:
  - icon: 📝
    title: Markdown
    details: Read the guide to get started.
    link: /guide.md
---
# Welcome
`,
  );
  await fs.writeFile(
    path.join(root, "content", "guide.md"),
    `# Guide

[GitHub](https://github.com/ubugeeei-prod/ox-content)

\`\`\`ts [src/example.ts]
const message = "Hello from a code block with a long line";
\`\`\`

${"Reading content.\n\n".repeat(80)}`,
  );
  const result = await buildSsg(
    resolveOptions({
      srcDir: "content",
      docs: false,
      search: false,
      ogViewer: false,
      i18n: {
        enabled: true,
        defaultLocale: "en",
        locales: [
          { code: "en", name: "English" },
          { code: "ja", name: "日本語" },
        ],
      },
      ssg: {
        readerChrome: { copy: true, externalLinks: true },
        localeSwitcher: true,
        theme: {
          ...docsPalette,
          css: docsSkinCss,
          sidebar: [{ text: "Guide", items: [{ text: "Getting started", link: "/guide.md" }] }],
        },
      },
    }),
    root,
  );
  expect(result.errors).toEqual([]);
});

test.afterAll(async () => {
  await fs.rm(root, { recursive: true, force: true });
});

test.beforeEach(async ({ page }) => {
  await page.route(`${origin}/**`, async (route) => {
    const pathname = new URL(route.request().url()).pathname;
    try {
      const body = await fs.readFile(
        path.join(root, "dist", pathname.endsWith("/") ? `${pathname}index.html` : pathname),
      );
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
  await page.emulateMedia({ reducedMotion: "reduce" });
});

test.describe("phone docs", () => {
  test.use({ hasTouch: true, isMobile: true });

  for (const width of [320, 390, 768]) {
    for (const colorScheme of ["light", "dark"] as const) {
      test(`keeps controls contained and tap feedback transient at ${width}px in ${colorScheme}`, async ({
        page,
      }, testInfo) => {
        await page.setViewportSize({ width, height: 844 });
        await page.emulateMedia({ colorScheme });
        await page.goto(`${origin}/guide/`);
        const footer = page.locator(".mobile-footer");
        await expect(page.locator(".mobile-preferences")).toHaveCount(0);
        const controls = footer.locator("button");
        await expect(controls).toHaveCount(4);
        const bar = (await footer.boundingBox())!;
        for (const control of await controls.all()) {
          const box = (await control.boundingBox())!;
          expect(box.height).toBeGreaterThanOrEqual(44);
          expect(box.y).toBeGreaterThanOrEqual(bar.y);
          expect(box.y + box.height).toBeLessThanOrEqual(bar.y + bar.height);
          expect(box.x).toBeGreaterThanOrEqual(0);
          expect(box.x + box.width).toBeLessThanOrEqual(width);
        }

        const language = footer.getByRole("button", { name: "Change language" });
        await language.tap();
        await expect(language).toHaveAttribute("aria-expanded", "true");
        await language.tap();
        await expect(language).toHaveAttribute("aria-expanded", "false");
        await expect(language).toHaveCSS("background-color", "rgba(0, 0, 0, 0)");
        await expect(language).toHaveCSS("outline-style", "none");

        await footer.getByRole("button", { name: "Theme", exact: true }).tap();
        await expect(page.locator("html")).toHaveAttribute(
          "data-theme",
          colorScheme === "dark" ? "light" : "dark",
        );
        await page.reload();
        await expect(page.locator("html")).toHaveAttribute(
          "data-theme",
          colorScheme === "dark" ? "light" : "dark",
        );
        await footer.getByRole("button", { name: "Theme", exact: true }).tap();

        await footer.getByRole("button", { name: "Menu", exact: true }).tap();
        const sidebar = page.locator(".sidebar");
        await expect(sidebar).toBeVisible();
        expect(await sidebar.evaluate((el) => getComputedStyle(el).backgroundColor)).toMatch(
          /^rgb\(/,
        );
        await expect(sidebar).toHaveCSS("padding-top", "8px");
        await testInfo.attach(`docs-menu-${width}-${colorScheme}`, {
          body: await page.screenshot({ path: testInfo.outputPath("menu.png") }),
          contentType: "image/png",
        });
        await page.keyboard.press("Escape");

        await expect(page.locator(".ox-copy")).toBeHidden();
        await expect(page.locator(".ox-external-icon")).toBeHidden();
        await expect(page.locator(".content p > a.ox-external")).toHaveCSS(
          "text-decoration-line",
          "underline",
        );
        const codePadding = await page.locator(".ox-code pre").evaluate((el) => {
          const style = getComputedStyle(el);
          return [style.paddingInlineStart, style.paddingInlineEnd];
        });
        expect(codePadding[1]).toBe(codePadding[0]);
        expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(
          width,
        );

        await page.goto(`${origin}/`);
        const icon = (await page.locator(".feature-icon").boundingBox())!;
        const title = (await page.locator(".feature-title").boundingBox())!;
        expect(icon.x + icon.width).toBeLessThanOrEqual(title.x);
        expect(Math.abs(icon.y - title.y)).toBeLessThan(8);
        await expect(page.locator(".feature-link")).toBeHidden();
        await expect(page.locator(".hero-action-alt")).toHaveCSS("text-decoration-line", "none");
        expect(
          await page
            .locator(".hero-action-alt")
            .evaluate((el) => getComputedStyle(el, "::after").content),
        ).toBe("none");
        await testInfo.attach(`docs-phone-${width}-${colorScheme}`, {
          body: await page.screenshot({ path: testInfo.outputPath("landing.png") }),
          contentType: "image/png",
        });
      });
    }
  }
});

test("desktop keeps code copying and keyboard focus", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`${origin}/guide/`);
  await expect(page.locator(".mobile-footer")).toBeHidden();
  const copy = page.locator(".ox-copy");
  await copy.focus();
  await expect(copy).toBeVisible();
  await expect(copy).not.toHaveCSS("outline-style", "none");
});
