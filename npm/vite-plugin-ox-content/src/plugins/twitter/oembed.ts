import type { Element } from "hast";
import { parseHtmlFragment } from "../../html-fragment";
import type { TweetData, TweetEntity } from "./types";
import { parseTweetReference } from "./url";
import { sanitizeScreenName } from "./validate";

export async function fetchOEmbedTweet(
  id: string,
  lang: string,
  signal: AbortSignal,
): Promise<TweetData | null> {
  const endpoint = new URL("https://publish.twitter.com/oembed");
  // The publisher accepts /i/status/, but returns 404 for /i/web/status/.
  endpoint.searchParams.set("url", `https://twitter.com/i/status/${id}`);
  endpoint.searchParams.set("omit_script", "true");
  endpoint.searchParams.set("lang", lang);
  endpoint.searchParams.set("dnt", "true");
  const response = await fetch(endpoint, {
    headers: { Accept: "application/json" },
    redirect: "error",
    signal,
  });
  if (!response.ok) return null;
  const data: unknown = await response.json();
  if (signal.aborted || !data || typeof data !== "object") return null;
  const { url, author_url, author_name, html } = data as Record<string, unknown>;
  if (
    typeof url !== "string" ||
    !url.startsWith("https://") ||
    parseTweetReference(url)?.id !== id ||
    typeof author_name !== "string" ||
    !author_name.trim() ||
    typeof html !== "string"
  )
    return null;

  const profile = httpsUrl(author_url);
  if (!profile || !["x.com", "twitter.com"].includes(profile.hostname)) return null;
  const handle = sanitizeScreenName(profile.pathname.match(/^\/([^/]+)\/?$/)?.[1]);
  if (!handle) return null;

  const body = extractBody(html, id);
  if (!body) return null;
  return { id_str: id, user: { name: author_name, screen_name: handle }, ...body };
}

function extractBody(html: string, id: string): Pick<TweetData, "text" | "entities"> | null {
  const quote = parseHtmlFragment(html).children.find(
    (node): node is Element => node.type === "element" && node.tagName === "blockquote",
  );
  if (!quote) return null;
  const paragraph = quote.children.find(
    (node): node is Element => node.type === "element" && node.tagName === "p",
  );
  if (!paragraph) return null;
  // The attribution link is outside the post body. Never use it as a body entity.
  for (const node of quote.children) {
    if (node.type !== "element" || node.tagName !== "a") continue;
    const href = node.properties.href;
    if (typeof href !== "string" || parseTweetReference(href)?.id !== id) return null;
  }

  let text = "";
  const urls: TweetEntity[] = [];
  function appendChildren(parent: Element): void {
    for (const node of parent.children) {
      if (node.type === "text") {
        text += node.value;
        continue;
      }
      if (node.type !== "element") continue;
      if (node.tagName === "br") {
        text += "\n";
      } else if (node.tagName === "a") {
        const start = text.length;
        appendChildren(node);
        const href = httpsUrl(node.properties.href);
        if (href && text.length > start) {
          urls.push({
            url: href.href,
            display_url: text.slice(start),
            indices: [start, text.length],
          });
        }
      } else if (["span", "strong", "em", "b", "i"].includes(node.tagName)) {
        appendChildren(node);
      }
    }
  }
  appendChildren(paragraph);
  if (!text.trim()) return null;
  return {
    // HAST has already decoded entities. Protect literal ampersands from
    // renderTweetText's syndication decode pass and keep decoded UTF-16 indices.
    text: text.replaceAll("&", "&amp;"),
    entities: { urls },
  };
}

function httpsUrl(value: unknown): URL | null {
  if (typeof value !== "string") return null;
  try {
    const url = new URL(value);
    return url.protocol === "https:" && !url.username && !url.password ? url : null;
  } catch {
    return null;
  }
}
