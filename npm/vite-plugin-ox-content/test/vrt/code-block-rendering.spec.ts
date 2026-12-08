import { test, expect } from "@playwright/test";
import * as fs from "node:fs/promises";
import * as path from "node:path";
import { buildSite, markedLineEdges, serve } from "./code-block-helpers";

/**
 * How a highlighted block is laid out, measured rather than photographed.
 *
 * Each case here is a way a block used to break that a screenshot of a short,
 * unscrolled sample never showed: a line's background that stopped where the
 * viewport did, a number drawn for a line that does not exist, a title that
 * scrolled away with the code under it. Measurements hold on any platform's
 * fonts, so these run wherever the suite does.
 */

test.describe("code block layout", () => {
  let root: string;
  const origin = "http://default.code.test";

  test.beforeAll(async () => {
    root = await buildSite(undefined);
  });
  test.afterAll(async () => {
    await fs.rm(root, { recursive: true, force: true });
  });
  test.beforeEach(async ({ page }) => {
    await serve(page, origin, path.join(root, "dist"));
    await page.emulateMedia({ reducedMotion: "reduce", colorScheme: "dark" });
  });

  for (const width of [390, 1280]) {
    test(`a marked line is painted to both edges of the frame at ${width}px`, async ({ page }) => {
      await page.setViewportSize({ width, height: 900 });
      await page.goto(`${origin}/index.html`);

      // At rest it starts at the frame's edge and reaches at least the other,
      // including the strip the copy button reserves.
      const resting = await markedLineEdges(page, false);
      expect(resting.length).toBeGreaterThanOrEqual(4);
      for (const edge of resting) {
        expect(Math.abs(edge.left)).toBeLessThanOrEqual(1);
        expect(edge.right).toBeGreaterThanOrEqual(-1);
      }
      // Scrolled to the end of a long line, it is still painted to the edge:
      // a line is as wide as the longest one, not as wide as the viewport.
      for (const edge of await markedLineEdges(page, true)) {
        expect(edge.right).toBeGreaterThanOrEqual(-1);
      }
    });
  }

  test("the element after a trailing newline is not a numbered line", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.goto(`${origin}/index.html`);
    const numbered = await page
      .locator(".content pre.line-numbers-mode")
      .first()
      .evaluate((pre) => {
        const lines = [...pre.querySelectorAll<HTMLElement>(".line")];
        return {
          numbers: lines.map((line) => line.getAttribute("data-line-number")).filter(Boolean),
          // A line with a number but no height draws its number over the
          // padding under the last real line.
          phantoms: lines.filter(
            (line) =>
              getComputedStyle(line).display !== "none" &&
              line.getBoundingClientRect().height === 0,
          ).length,
        };
      });
    expect(numbered.numbers).toEqual(["98", "99", "100"]);
    expect(numbered.phantoms).toBe(0);
  });

  test("a marker edge leaves a marked line's text in its column", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.goto(`${origin}/index.html`);
    const columns = await page
      .locator(".content pre.has-diff")
      .first()
      .evaluate((pre) => {
        const startOf = (line: Element) => {
          const text = document.createTreeWalker(line, NodeFilter.SHOW_TEXT).nextNode();
          const range = document.createRange();
          range.setStart(text!, 0);
          range.setEnd(text!, 1);
          return range.getBoundingClientRect().left;
        };
        return [...pre.querySelectorAll(".line")]
          .filter((line) => line.textContent)
          .map((line) => Math.round(startOf(line) * 10) / 10);
      });
    expect(columns.length).toBe(4);
    expect(new Set(columns).size).toBe(1);
  });

  test("a title stays put while its code scrolls, and wraps on a phone", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 900 });
    await page.goto(`${origin}/index.html`);
    const pre = page.locator(".content pre[data-code-title]").first();

    const title = await pre.evaluate((element) => {
      const style = getComputedStyle(element, "::before");
      return {
        position: style.position,
        // A path too long for the frame takes a second line instead of
        // running under the frame's edge.
        lines: Math.round(Number.parseFloat(style.height) / Number.parseFloat(style.lineHeight)),
        width:
          Number.parseFloat(style.width) +
          Number.parseFloat(style.paddingLeft) +
          Number.parseFloat(style.paddingRight),
        frame: element.clientWidth,
      };
    });
    expect(title.position).toBe("sticky");
    expect(title.lines).toBeGreaterThanOrEqual(2);
    expect(Math.abs(title.width - title.frame)).toBeLessThanOrEqual(1);

    // The bar covers both top corners of the frame before and after the code
    // has been scrolled to its far end underneath it. A pseudo-element has no
    // box to ask for, so hit-testing finds it: with the bar the only thing
    // that takes pointer events, a point answers with the block exactly where
    // the bar is. Pixels would differ with a platform's text rendering.
    await page.addStyleTag({
      content: `* { pointer-events: none !important }
        .content pre[data-code-title]::before { pointer-events: auto !important }`,
    });
    const corners = () =>
      pre.evaluate((element) => {
        element.scrollIntoView({ block: "center" });
        const box = element.getBoundingClientRect();
        const covered = (x: number) => document.elementFromPoint(x, box.top + 10) === element;
        return [covered(box.left + 16), covered(box.right - 16)];
      });
    expect(await corners()).toEqual([true, true]);
    await pre.evaluate((element) => {
      element.scrollLeft = element.scrollWidth;
    });
    expect(await pre.evaluate((element) => element.scrollLeft)).toBeGreaterThan(100);
    expect(await corners()).toEqual([true, true]);
  });

  test("code runs left to right on a right-to-left page", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.goto(`${origin}/index.html`);
    await page.evaluate(() => document.documentElement.setAttribute("dir", "rtl"));
    const layout = await page
      .locator(".content .ox-code")
      .first()
      .evaluate((wrapper) => {
        const pre = wrapper.querySelector("pre")!;
        const button = wrapper.querySelector(".ox-copy")!;
        const line = pre.querySelector(".line")!;
        const frame = pre.getBoundingClientRect();
        const text = document.createTreeWalker(line, NodeFilter.SHOW_TEXT).nextNode()!;
        const range = document.createRange();
        range.setStart(text, 0);
        range.setEnd(text, 1);
        return {
          direction: getComputedStyle(pre).direction,
          // The first character sits in the left half, the button in the right
          // strip the block reserves for it.
          firstCharacter: range.getBoundingClientRect().left - frame.left,
          button: frame.right - button.getBoundingClientRect().right,
          width: frame.width,
        };
      });
    expect(layout.direction).toBe("ltr");
    expect(layout.firstCharacter).toBeLessThan(layout.width / 2);
    expect(layout.button).toBeLessThan(40);
  });
});
