/** Only an explicit Markdown range can opt a client in. More specific HTML ranges win over wildcards. */
export function prefersMarkdown(accept: string | null | undefined): boolean {
  if (!accept?.toLowerCase().includes("text/markdown")) return false;
  const weights = new Map<string, number>();
  for (const range of accept.toLowerCase().split(",")) {
    const [type, ...params] = range.split(";").map((part) => part.trim());
    let weight = 1;
    for (const param of params) {
      if (!/^q\s*=/u.test(param)) continue;
      const value = param.slice(param.indexOf("=") + 1).trim();
      weight = /^(?:0(?:\.\d{0,3})?|1(?:\.0{0,3})?)$/u.test(value) ? Number(value) : 0;
      break;
    }
    weights.set(type, Math.max(weight, weights.get(type) ?? 0));
  }
  const markdown = weights.get("text/markdown") ?? 0;
  const html = weights.get("text/html") ?? weights.get("text/*") ?? weights.get("*/*") ?? 0;
  return markdown > 0 && markdown >= html;
}

export function pageRoute(pathname: string, extension: string): string {
  const index = "/index" + extension;
  return pathname.endsWith(index) ? pathname.slice(0, -index.length) || "/" : pathname;
}
