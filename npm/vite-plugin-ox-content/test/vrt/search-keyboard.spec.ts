import { test, expect } from "@playwright/test";
import { readFileSync } from "node:fs";

const script = readFileSync(
  new URL("../../../../crates/ox_content_ssg/src/ssg.js", import.meta.url),
  "utf8",
)
  .split("// ox-content:search:start")[1]
  .split("// ox-content:search:end")[0];

test("keyboard selection scrolls only the results and resets for new queries", async ({ page }) => {
  await page.setContent(`<style>
    body{height:3000px}
    .search-modal-overlay{position:fixed;top:0}
    .search-results{height:130px;overflow-y:auto}
    .search-result{display:block;height:47px}
  </style>
  <div class="search-modal-overlay"><input class="search-input"><div class="search-results"></div></div>`);
  const documents = Array.from({ length: 12 }, (_, i) => ({
    id: String(i),
    url: "/" + i,
    title: "Page " + i,
    body: "Page",
    headings: [],
  }));
  await page.addScriptTag({
    content: `window.fetch=async()=>({json:async()=>(${JSON.stringify({ documents, doc_count: documents.length, avg_dl: 4, packed: 1, index: { page: documents.flatMap((_, i) => [i === 0 ? 0 : 1, 1]) } })})});
    ${script}
    window.__oxContentInitSearch().openSearch();
    window.scrollTo(0,400);`,
  });
  const input = page.locator("input");
  await input.fill("pag");
  const rows = page.locator(".search-result");
  await expect(rows).toHaveCount(10);
  for (const key of ["ArrowDown", "ArrowUp", "ArrowDown"]) {
    for (let i = 0; i < 9; i++) {
      await input.press(key);
      expect(
        await page.locator(".selected").evaluate((row) => {
          const list = row.parentElement!.getBoundingClientRect();
          const item = row.getBoundingClientRect();
          return item.top >= list.top && item.bottom <= list.bottom;
        }),
      ).toBe(true);
    }
    await expect(input).toBeFocused();
    expect(await page.evaluate(() => scrollY)).toBe(400);
  }
  await input.fill("page");
  await expect(rows.first()).toHaveClass(/selected/);
  expect(await page.locator(".search-results").evaluate((el) => el.scrollTop)).toBe(0);
});
