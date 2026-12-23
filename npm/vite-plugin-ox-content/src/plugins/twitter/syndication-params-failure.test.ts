import { afterEach, expect, it, vi } from "vite-plus/test";
import { transformMediaEmbeds } from "../media";

vi.mock("./syndication-params", () => ({
  generateSyndicationParams: () => {
    throw new Error("snapshot is incompatible");
  },
}));

afterEach(() => {
  vi.unstubAllGlobals();
});

it("renders a link card when the parameter generator throws", async () => {
  const request = vi.fn<typeof fetch>();
  vi.stubGlobal("fetch", request);
  const html = await transformMediaEmbeds(
    '<Tweet url="https://x.com/yamanoku/status/2126953618284908812" />',
    { twitter: { fetch: true, cache: false } },
  );
  expect(request).not.toHaveBeenCalled();
  expect(html).toContain('href="https://x.com/yamanoku/status/2126953618284908812"');
  expect(html).not.toContain("ox-tweet--fetched");
});
