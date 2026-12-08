import { test, expect } from "@playwright/test";
import * as fs from "node:fs/promises";
import * as path from "node:path";
import { tokyoNight } from "../../../theme-color/tokyo-night/src/index";
import { buildSite, camel, lowestCodeContrast, markedLineEdges, serve } from "./code-block-helpers";

/**
 * The code block fixture under every published skin, in both color modes.
 *
 * A skin is form only, so it cannot name a color — but it can still put the
 * page's ink on the code surface, or lay a block out so a marked line stops
 * short. Both are measured here rather than photographed, 27 times over.
 */

// Every published skin, rendered through the real SSG build.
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

test.describe("code blocks under every skin", () => {
  test.describe.configure({ mode: "parallel" });

  for (const id of SKINS) {
    test(`${id} keeps code readable and marked lines whole`, async ({ page }) => {
      const mod = await import(`../../../theme/${id}/src/index.ts`);
      const root = await buildSite([mod[camel(id)], tokyoNight]);
      try {
        const origin = `http://${id}.code.test`;
        await serve(page, origin, path.join(root, "dist"));
        for (const colorScheme of ["light", "dark"] as const) {
          await page.emulateMedia({ reducedMotion: "reduce", colorScheme });
          await page.setViewportSize({ width: 390, height: 900 });
          await page.goto(`${origin}/index.html`);
          expect(
            await page.evaluate(() => document.documentElement.scrollWidth),
            `${colorScheme} page width`,
          ).toBeLessThanOrEqual(390);

          const lowest = await lowestCodeContrast(page);
          expect(lowest.ratio, `${colorScheme}: "${lowest.text}"`).toBeGreaterThanOrEqual(4.5);
        }

        // Skins that wrap every line have nothing to scroll; the rest must
        // paint a marked line to the frame's far edge once scrolled there.
        for (const edge of await markedLineEdges(page, true)) {
          expect(edge.right).toBeGreaterThanOrEqual(-1.5);
        }
      } finally {
        await fs.rm(root, { recursive: true, force: true });
      }
    });
  }
});
