import { afterEach, describe, expect, it } from "vite-plus/test";
import { clearTweetCache, fetchTweetData } from "./fetch";
import { generateSyndicationParams } from "./syndication-params";

const originalFetch = globalThis.fetch;
const tweetId = "1203977888053071872";

afterEach(() => {
  globalThis.fetch = originalFetch;
  clearTweetCache();
});

describe("X syndication query parameters", () => {
  // Expected values were captured from the syndication request for this official embed.
  // https://platform.twitter.com/embed/Tweet.html?id=1203977888053071872
  it.each(["en", "ja"])("generates the opaque parameters for lang=%s", async (lang) => {
    await expect(generateSyndicationParams(tweetId, lang)).resolves.toEqual({
      id: tweetId,
      lang,
      token: "2x2eovrgg27",
      mu1x3m: "6cllwen86zj",
      tw1c99: "rnxz6k8tbn0o",
      "288an3": "1eg0a84lcmfd",
      u70f8z: "1t8z1l30k2o6",
      mgnb36: "kao8jznjgm5m",
      ylh0em: "z9to5282kv0j",
      bzmgmp: "g398w42rgtxh",
      gpr6d2: "35fm8ttdnik",
      "4rgf1x": "2tegem81itbz",
    });
  });

  it("sends the generated parameters and platform Origin with tweet requests", async () => {
    let requestUrl: URL | undefined;
    let requestHeaders: HeadersInit | undefined;
    globalThis.fetch = async (input, init) => {
      requestUrl = new URL(
        typeof input === "string" ? input : input instanceof URL ? input.href : input.url,
      );
      requestHeaders = init?.headers;
      return {
        ok: true,
        json: async () => ({ text: "hello", user: { name: "Test", screen_name: "test" } }),
      } as Response;
    };

    await fetchTweetData(tweetId, {
      fetch: true,
      lang: "en",
      timeout: 1000,
      cache: false,
      cacheDir: ".cache",
      mediaOutputDir: ".",
      mediaPublicPath: "/",
      downloadVideo: false,
      maxVideoBytes: 1024,
      appearance: "compact",
      timeZone: "UTC",
    });

    expect(requestUrl?.searchParams.get("id")).toBe(tweetId);
    expect(requestUrl?.searchParams.get("lang")).toBe("en");
    expect(requestUrl?.searchParams.get("token")).toBe("2x2eovrgg27");
    expect(requestUrl?.searchParams.get("mu1x3m")).toBe("6cllwen86zj");
    expect(new Headers(requestHeaders).get("origin")).toBe("https://platform.twitter.com");
  });
});
