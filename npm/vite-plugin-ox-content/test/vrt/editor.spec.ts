import { expect, test } from "@playwright/test";
import { injectPageEditor } from "../../src/page-editor";
import { createDocsResolvedOptions } from "../fixtures/docs-fixture";

test("visual editing retains extended Markdown and sends only after review", async ({ page }) => {
  const options = createDocsResolvedOptions();
  options.ssg.wysiwyg = true;
  options.ssg.pullRequest = { endpoint: "/api/pr" };
  const source =
    "---\ntitle: Test\n---\n# Guide\n\n**Strong**\n\n```html\n</script><script>throw 1</script>\n```\n";
  const html = injectPageEditor(
    "<html><body></body></html>",
    options,
    "content",
    "content/guide.md",
    source,
    {},
  );
  const requests: unknown[] = [];
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await page.route("https://docs.test/**", async (route) => {
    if (route.request().url().endsWith("/api/pr")) {
      requests.push(route.request().postDataJSON());
      await route.fulfill({ json: { url: "https://github.com/org/docs/pull/1" } });
    } else await route.fulfill({ contentType: "text/html", body: html });
  });
  await page.goto("https://docs.test/guide");
  expect(errors).toEqual([]);
  await page.getByText("Edit page", { exact: true }).click();
  await expect(page.locator("article strong")).toHaveText("Strong");
  await page.locator("article h1").click();
  await page.keyboard.press("End");
  await page.keyboard.insertText(" 文");
  await page.getByText("Markdown", { exact: true }).click();
  const markdown = source.replace("# Guide", "# Guide 文");
  await expect(page.locator("textarea")).toHaveValue(markdown);
  await page.getByText("Review changes").click();
  await expect(page.locator("ins")).toContainText("# Guide 文");
  expect(requests).toHaveLength(0);
  await page.getByText("Create draft PR").click();
  await expect(page.getByText("View pull request")).toBeVisible();
  expect(requests).toEqual([{ file: "guide.md", original: source, markdown }]);
});
