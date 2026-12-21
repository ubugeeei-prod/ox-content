import { describe, expect, it } from "vite-plus/test";
import { parseBlogFeed } from "./blog-feed-parse";

const RSS = `<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0">
  <channel>
    <title>Notes</title>
    <language>en</language>
    <item>
      <title>Older</title>
      <link>https://example.com/older/</link>
      <guid>https://example.com/older/</guid>
      <pubDate>Wed, 01 Mar 2024 10:00:00 +0900</pubDate>
      <description>Older summary</description>
    </item>
    <item>
      <title>Newer</title>
      <link>https://example.com/newer</link>
      <guid isPermaLink="false">urn:uuid:newer</guid>
      <pubDate>Wed, 01 Mar 2024 01:00:00 GMT</pubDate>
    </item>
    <item>
      <title></title>
      <link>https://example.com/missing</link>
    </item>
  </channel>
</rss>
`;

const ATOM = `<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns="http://www.w3.org/2005/Atom" xml:lang="ja">
  <title>Atom</title>
  <entry>
    <title>Atom post</title>
    <id>tag:example.com,2024:atom</id>
    <link rel="related" href="https://example.com/related"/>
    <link rel="alternate" href="https://example.com/atom-post"/>
    <published>2024-02-01T00:00:00Z</published>
    <summary>Atom summary</summary>
  </entry>
</feed>
`;

describe("parseBlogFeed", () => {
  it("normalizes RSS items and skips entries without a title or https link", () => {
    const items = parseBlogFeed(RSS);
    expect(items).toHaveLength(2);
    expect(items[0]).toMatchObject({
      title: "Older",
      link: "https://example.com/older",
      id: "https://example.com/older/",
      language: "en",
      summary: "Older summary",
    });
    expect(items[0]?.date?.unix).toBe(items[1]?.date?.unix);
    expect(items[1]).toMatchObject({
      title: "Newer",
      link: "https://example.com/newer",
      id: "urn:uuid:newer",
    });
  });

  it("prefers Atom alternate links and keeps a stable id", () => {
    const items = parseBlogFeed(ATOM);
    expect(items).toEqual([
      expect.objectContaining({
        title: "Atom post",
        link: "https://example.com/atom-post",
        id: "tag:example.com,2024:atom",
        language: "ja",
        summary: "Atom summary",
      }),
    ]);
  });

  it("reduces entity-escaped HTML summaries to text and keeps titles literal", () => {
    const item = (title: string, description: string) =>
      parseBlogFeed(
        `<rss><channel><item><title>${title}</title><link>https://example.com/a</link>` +
          `<description>${description}</description></item></channel></rss>`,
      )[0];
    const escaped = "&lt;p&gt;Tom &amp;amp; Jerry &lt;b&gt;now&lt;/b&gt;&lt;/p&gt;";

    expect(item("Use &lt;T&gt; generics", escaped)).toMatchObject({
      title: "Use <T> generics",
      summary: "Tom & Jerry now",
    });
    expect(item("CDATA", "<![CDATA[<p>Hi &amp; bye</p>]]>")?.summary).toBe("Hi & bye");
    // Plain text that merely compares values is not markup.
    expect(item("Text", "a &lt; b and c &gt; d")?.summary).toBe("a < b and c > d");
    expect(item("Text", "a&lt;b and c&gt;d")?.summary).toBe("a<b and c>d");
    // A quoted attribute value may hold `>`.
    expect(item("Attr", '&lt;span title="1 &gt; 0"&gt;Hello&lt;/span&gt;')?.summary).toBe("Hello");
    // A tag may span adjacent CDATA sections.
    const split = "<![CDATA[<b]]><![CDATA[>Hello</b>]]>";
    expect(item(split, split)).toMatchObject({ title: "Hello", summary: "Hello" });
    // CDATA HTML is decoded once, so its escaped text stays literal.
    expect(item("CDATA", "<![CDATA[<p>Use &lt;T&gt; generics</p>]]>")?.summary).toBe(
      "Use <T> generics",
    );
  });

  it("strips escaped markup only from Atom summaries typed as HTML", () => {
    const summary = (attrs: string, value: string) =>
      parseBlogFeed(
        `<feed><entry><title>A</title><link href="https://example.com/a"/>` +
          `<summary${attrs}>${value}</summary></entry></feed>`,
      )[0]?.summary;

    expect(summary("", "Use &lt;T&gt; generics")).toBe("Use <T> generics");
    expect(summary(' type="text"', "Use &lt;T&gt; generics")).toBe("Use <T> generics");
    expect(summary(' type="html"', "&lt;p&gt;Use &amp;lt;T&amp;gt; generics&lt;/p&gt;")).toBe(
      "Use <T> generics",
    );
  });

  it("keeps a feed whose text holds an out-of-range character reference", () => {
    const items = parseBlogFeed(
      "<rss><channel><item><title>Bad &#x110000; &#55296; ok &#128512;</title>" +
        "<link>https://example.com/a</link></item></channel></rss>",
    );
    expect(items).toHaveLength(1);
    expect(items[0]?.title).toBe("Bad &#x110000; &#55296; ok \u{1F600}");
  });

  it("rejects HTML pages and malformed XML", () => {
    expect(() => parseBlogFeed("<!DOCTYPE html><html><body>not a feed</body></html>")).toThrow(
      "not a feed",
    );
    expect(() => parseBlogFeed('{ "items": [] }')).toThrow("malformed XML");
  });
});
