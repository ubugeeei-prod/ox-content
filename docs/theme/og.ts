/**
 * OG card for the Ox Content docs, drawn to match the site: the dark monochrome
 * palette, Inter display type, and no fills or rules. The landing page passes
 * its hero copy; every other page shows its own title and description.
 *
 * Rendered by the Chromium backend. Local paths resolve against docs/public,
 * and the Linux build provides Noto Sans CJK JP even without Google Fonts.
 */

interface OgProps {
  title: string;
  description?: string;
  siteName?: string;
  hero?: { text?: string; tagline?: string };
  [key: string]: unknown;
}

const INK = "#ececef";
const MUTED = "#8e8e96";
const BG = "#09090b";

const FONTS =
  "https://fonts.googleapis.com/css2?family=Inter:opsz,wght@14..32,400..700&family=Noto+Sans+JP:wght@400..700&display=block";

function escapeHtml(value: string): string {
  return value
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function clamp(lines: number): string {
  return `overflow:hidden;display:-webkit-box;-webkit-line-clamp:${lines};-webkit-box-orient:vertical;`;
}

export default function docsOgTemplate(props: OgProps): string {
  const heroText = props.hero?.text?.trim();
  const title = heroText || props.title;
  const description = (heroText ? props.hero?.tagline : props.description)?.trim() ?? "";
  const isJa = /[぀-ヿ一-鿿]/.test(title + description);
  const size = title.length > 48 ? 64 : 80;

  return `<link rel="stylesheet" href="${FONTS}">
<div lang="${isJa ? "ja" : "en"}" style="width:100%;height:100%;box-sizing:border-box;display:flex;flex-direction:column;padding:76px 84px 68px;background:${BG};color:${INK};font-family:'Inter','Noto Sans CJK JP','Noto Sans JP',system-ui,sans-serif;font-optical-sizing:auto;-webkit-font-smoothing:antialiased;">
  <img src="/oxcontent-light.svg" alt="" style="height:58px;width:auto;align-self:flex-start;">
  <div style="flex:1;display:flex;flex-direction:column;justify-content:flex-end;gap:26px;max-width:960px;">
    <h1 style="margin:0;font-size:${size}px;font-weight:600;line-height:${isJa ? 1.2 : 1.08};padding-bottom:0.06em;letter-spacing:${isJa ? "0" : "-0.028em"};${isJa ? "word-break:auto-phrase;" : ""}text-wrap:balance;${clamp(3)}">${escapeHtml(title)}</h1>
    ${description ? `<p style="margin:0;max-width:880px;font-size:28px;font-weight:400;line-height:1.45;color:${MUTED};letter-spacing:${isJa ? "0.02em" : "0"};${isJa ? "word-break:auto-phrase;" : ""}text-wrap:pretty;${clamp(2)}">${escapeHtml(description)}</p>` : ""}
  </div>
  <div style="margin-top:44px;font-size:22px;font-weight:500;color:${MUTED};letter-spacing:0.01em;">ox-content.dev</div>
</div>`;
}
