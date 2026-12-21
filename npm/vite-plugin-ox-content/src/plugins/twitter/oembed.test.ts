import { writeFile } from "node:fs/promises";
import { afterEach, describe, expect, it, vi } from "vite-plus/test";
import { transformMediaEmbeds } from "../media";
import { clearTweetCache } from "./fetch";
import { transformFetchedTweets } from "./transform";

vi.mock("node:fs/promises", async (importOriginal) => ({
  ...(await importOriginal<typeof import("node:fs/promises")>()),
  readFile: vi.fn().mockRejectedValue(new Error("cache miss")),
  mkdir: vi.fn(),
  writeFile: vi.fn(),
}));

const hashtag =
  '<a href="https://x.com/hashtag/yapcramen?src=hash&amp;ref_src=twsrc%5Etfw">#yapcramen</a>';
const photo = '<a href="https://t.co/w3mfQuj5TG">pic.twitter.com/w3mfQuj5TG</a>';
const options = { fetch: true, lang: "ja", cache: false };
const input = '<Tweet url="https://x.com/yamanoku/status/2126953618284908812" />';

function oembed(
  body: string,
  handle = "yamanoku",
  name = "やまのく🐶",
  id = "2126953618284908812",
) {
  const author_url = `https://x.com/${handle}`;
  const url = `${author_url}/status/${id}`;
  return {
    url,
    author_name: name,
    author_url,
    html: `<blockquote class="twitter-tweet" data-lang="ja" data-dnt="true"><p lang="ja" dir="ltr">${body}</p>&mdash; ${name} (@${handle}) <a href="${url}?ref_src=twsrc%5Etfw">2026年11月29日</a></blockquote>\n\n`,
  };
}

function mockRequests(...responses: Response[]) {
  const request = vi.fn<typeof fetch>();
  for (const response of responses) request.mockResolvedValueOnce(response);
  vi.stubGlobal("fetch", request);
  return request;
}

afterEach(() => {
  clearTweetCache();
  vi.unstubAllGlobals();
  vi.clearAllMocks();
  vi.useRealTimers();
});

describe("official Twitter oEmbed fallback", () => {
  it("renders both Japanese posts after 403 and keeps the photo link", async () => {
    const request = mockRequests(
      new Response(null, { status: 403 }),
      Response.json(oembed(`${hashtag} ${photo}`)),
      new Response(null, { status: 403 }),
      Response.json(
        oembed(
          `過去一番の勢いで ${hashtag} がpostされていて嬉しいw`,
          "fujiwara",
          "fujiwara",
          "2127025980925763891",
        ),
      ),
    );
    const html = await transformMediaEmbeds(
      `${input}\n<Tweet url="https://x.com/fujiwara/status/2127025980925763891" />`,
      { twitter: options },
    );
    expect(request).toHaveBeenCalledTimes(4);
    for (const [index, id] of ["2126953618284908812", "2127025980925763891"].entries()) {
      const [primary, init] = request.mock.calls[index * 2];
      const [fallback, retry] = request.mock.calls[index * 2 + 1];
      expect(primary).toMatchObject({
        origin: "https://cdn.syndication.twimg.com",
        pathname: "/tweet-result",
      });
      expect(fallback).toMatchObject({
        href: `https://publish.twitter.com/oembed?url=https%3A%2F%2Ftwitter.com%2Fi%2Fstatus%2F${id}&omit_script=true&lang=ja&dnt=true`,
      });
      expect(init?.signal).toBeInstanceOf(AbortSignal);
      expect(retry?.signal).toBe(init?.signal);
    }
    expect(html.match(/ox-tweet--fetched/g)).toHaveLength(2);
    expect(html).toContain("やまのく🐶");
    expect(html).toContain("@yamanoku");
    expect(html).toContain('href="https://t.co/w3mfQuj5TG"');
    expect(html).toContain(">pic.twitter.com/w3mfQuj5TG</a>");
    expect(html).toContain("@fujiwara");
    expect(html).toContain(
      '過去一番の勢いで <a href="https://x.com/hashtag/yapcramen?src=hash&amp;ref_src=twsrc%5Etfw"',
    );
    expect(html).toContain(">#yapcramen</a> がpostされていて嬉しいw");
    expect(html).not.toContain("2026年11月29日");
  });

  it("escapes decoded text once and rebuilds only HTTPS links in full cards", async () => {
    const data = oembed(
      '🐶 &amp;lt; &lt;b&gt;<br>次\n<a href="https://t.co/a" onclick="bad()">A &amp; B</a>' +
        '<a href="javascript:bad()">plain</a><a href="http://example.com/">http</a>' +
        '<script>bad()</script><img src="bad">',
    );
    mockRequests(
      new Response(null, { status: 503 }),
      Response.json({ ...data, author_name: "<犬> & Co" }),
    );
    const html = await transformFetchedTweets(input, { ...options, appearance: "full" });
    expect(html).toContain("&lt;犬&gt; &amp; Co");
    expect(html).toContain('🐶 &amp;lt; &lt;b&gt;<br>次<br><a href="https://t.co/a"');
    expect(html).toContain(">A &amp; B</a>plainhttp");
    expect(html).not.toMatch(
      /javascript:|http:\/\/example|onclick|bad\(\)|<script|<img|<blockquote/,
    );
  });

  it("leaves both caches free for a recovered syndication response", async () => {
    const request = mockRequests(
      new Response(null, { status: 502 }),
      Response.json(oembed("fallback")),
      Response.json({ text: "recovered", user: { name: "犬", screen_name: "yamanoku" } }),
    );
    const cached = { ...options, cache: true };
    await expect(transformFetchedTweets(input, cached)).resolves.toContain("fallback");
    expect(writeFile).not.toHaveBeenCalled();
    await expect(transformFetchedTweets(input, cached)).resolves.toContain("recovered");
    expect(writeFile).toHaveBeenCalledOnce();
    expect(request).toHaveBeenCalledTimes(3);
  });

  it("does not fetch when disabled or retry missing, removed or tombstoned posts", async () => {
    const request = mockRequests(
      new Response(null, { status: 404 }),
      new Response(null, { status: 410 }),
      Response.json({ __typename: "TweetTombstone" }),
    );
    await expect(transformFetchedTweets(input, { fetch: false })).resolves.toBe(input);
    expect(request).not.toHaveBeenCalled();
    for (let i = 1; i <= 3; i++) {
      await expect(transformFetchedTweets(input, options)).resolves.toBe(input);
      expect(request).toHaveBeenCalledTimes(i);
    }
  });

  it.each([
    Response.json(oembed("wrong", "yamanoku", "犬", "123")),
    Response.json({ ...oembed("wrong"), html: oembed("wrong", "yamanoku", "犬", "123").html }),
    Response.json({ ...oembed("wrong"), author_url: "https://example.com/yamanoku" }),
    Response.json({ ...oembed("wrong"), html: "<script>bad()</script>" }),
    new Response("invalid JSON"),
    new Response(null, { status: 503 }),
  ])("stops after one unsuccessful fallback (%#)", async (response) => {
    const request = mockRequests(new Response(null, { status: 403 }), response);
    await expect(transformFetchedTweets(input, options)).resolves.toBe(input);
    expect(request).toHaveBeenCalledTimes(2);
  });

  it("does not start a fallback after timeout", async () => {
    vi.useFakeTimers();
    const request = mockRequests().mockImplementationOnce(async () => {
      vi.advanceTimersByTime(100);
      return new Response(null, { status: 503 });
    });
    await expect(transformFetchedTweets(input, { ...options, timeout: 100 })).resolves.toBe(input);
    expect(request).toHaveBeenCalledOnce();
  });

  it("aborts the fallback when the original timeout expires", async () => {
    vi.useFakeTimers();
    const request = mockRequests()
      .mockImplementationOnce(async () => {
        vi.advanceTimersByTime(75);
        return new Response(null, { status: 503 });
      })
      .mockImplementationOnce(async () => {
        vi.advanceTimersByTime(25);
        return Response.json(oembed("too late"));
      });
    await expect(transformFetchedTweets(input, { ...options, timeout: 100 })).resolves.toBe(input);
    expect(request.mock.calls[1][1]?.signal?.aborted).toBe(true);
  });
});
