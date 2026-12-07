/**
 * OG Viewer - Dev tool for previewing Open Graph metadata
 *
 * Accessible at /__og-viewer during development.
 * Shows all pages with their OG metadata, validation warnings,
 * and social card previews.
 */

import * as fs from "fs";
import * as path from "path";
import { glob } from "glob";
import type { Plugin } from "vite";
import type { ResolvedOptions } from "./types";
import { hoistFrontmatterAboveComponentScript } from "./component-script";
import { normalizeVitePressFrontmatter } from "./vitepress";
import { markdownGlobPattern, stripMarkdownExtension } from "./markdown";

// =============================================================================
// Types
// =============================================================================

interface PageOgData {
  path: string;
  urlPath: string;
  title: string;
  description: string;
  author: string;
  tags: string[];
  ogImageUrl: string;
  warnings: { level: "error" | "warning"; message: string }[];
}

// =============================================================================
// Data Collection
// =============================================================================

function parseFrontmatter(content: string): Record<string, unknown> {
  const match = content.match(/^---\r?\n([\s\S]*?)\r?\n---/);
  if (!match) return {};

  const yaml = match[1];
  const result: Record<string, unknown> = {};

  for (const line of yaml.split("\n")) {
    const kv = line.match(/^(\w[\w-]*):\s*(.*)$/);
    if (!kv) continue;
    const [, key, rawValue] = kv;
    let value: unknown = rawValue.trim();

    // Handle arrays (simple inline: [a, b])
    if (typeof value === "string" && value.startsWith("[") && value.endsWith("]")) {
      value = value
        .slice(1, -1)
        .split(",")
        .map((s) => s.trim().replace(/^['"]|['"]$/g, ""))
        .filter(Boolean);
    }
    // Strip quotes
    else if (typeof value === "string" && /^['"].*['"]$/.test(value)) {
      value = value.slice(1, -1);
    }
    // Booleans
    else if (value === "true") value = true;
    else if (value === "false") value = false;

    result[key] = value;
  }

  return result;
}

function extractTitle(content: string, frontmatter: Record<string, unknown>): string {
  if (typeof frontmatter.title === "string" && frontmatter.title) {
    return frontmatter.title;
  }
  // Fallback: first # heading
  const match = content.match(/^#\s+(.+)$/m);
  return match ? match[1].trim() : "";
}

function getUrlPath(filePath: string, srcDir: string, extensions: readonly string[]): string {
  let rel = path.relative(srcDir, filePath).replace(/\\/g, "/");
  rel = stripMarkdownExtension(rel, extensions);
  if (rel === "index") return "/";
  if (rel.endsWith("/index")) rel = rel.slice(0, -"/index".length);
  return "/" + rel;
}

function computeOgImageUrl(
  urlPath: string,
  base: string,
  siteUrl?: string,
  generateOgImage?: boolean,
  staticOgImage?: string,
): string {
  if (!generateOgImage) return staticOgImage || "";

  const cleanBase = base.endsWith("/") ? base : base + "/";
  let relativePath: string;
  if (urlPath === "/") {
    relativePath = `${cleanBase}og-image.png`;
  } else {
    relativePath = `${cleanBase}${urlPath.replace(/^\//, "")}/og-image.png`;
  }

  if (siteUrl) {
    const cleanSiteUrl = siteUrl.replace(/\/$/, "");
    return `${cleanSiteUrl}${relativePath}`;
  }
  return relativePath;
}

function validatePage(
  page: { title: string; description: string; ogImageUrl: string },
  options: ResolvedOptions,
): { level: "error" | "warning"; message: string }[] {
  const warnings: { level: "error" | "warning"; message: string }[] = [];

  if (!page.title) {
    warnings.push({ level: "error", message: "title is missing" });
  } else if (page.title.length > 70) {
    warnings.push({ level: "warning", message: `title is too long (${page.title.length}/70)` });
  }

  if (!page.description) {
    warnings.push({ level: "warning", message: "description is missing" });
  } else if (page.description.length > 200) {
    warnings.push({
      level: "warning",
      message: `description is too long (${page.description.length}/200)`,
    });
  }

  const generateOgImage = options.ogImage || options.ssg.generateOgImage;
  if (generateOgImage && !options.ssg.siteUrl) {
    warnings.push({ level: "warning", message: "ogImage enabled but siteUrl is not set" });
  }

  return warnings;
}

async function collectPages(options: ResolvedOptions, root: string): Promise<PageOgData[]> {
  const srcDir = path.resolve(root, options.srcDir);
  const files = await glob(markdownGlobPattern(srcDir, options.extensions), { absolute: true });

  const pages: PageOgData[] = [];
  const generateOgImage = options.ogImage || options.ssg.generateOgImage;

  for (const file of files.sort()) {
    const content = fs.readFileSync(file, "utf-8");
    const frontmatter = normalizeVitePressFrontmatter(
      parseFrontmatter(hoistFrontmatterAboveComponentScript(content)),
    );

    // Skip entry layout pages (they are landing pages, not content pages)
    if (frontmatter.layout === "entry") continue;

    const title = extractTitle(content, frontmatter);
    const description = typeof frontmatter.description === "string" ? frontmatter.description : "";
    const author = typeof frontmatter.author === "string" ? frontmatter.author : "";
    const tags = Array.isArray(frontmatter.tags)
      ? (frontmatter.tags as string[])
      : typeof frontmatter.tags === "string"
        ? [frontmatter.tags]
        : [];

    const urlPath = getUrlPath(file, srcDir, options.extensions);
    const ogImageUrl = computeOgImageUrl(
      urlPath,
      options.base,
      options.ssg.siteUrl,
      generateOgImage,
      options.ssg.ogImage,
    );

    const page = {
      path: path.relative(srcDir, file),
      urlPath,
      title,
      description,
      author,
      tags,
      ogImageUrl,
      warnings: [] as PageOgData["warnings"],
    };
    page.warnings = validatePage(page, options);
    pages.push(page);
  }

  return pages;
}

// =============================================================================
// HTML Rendering
// =============================================================================

/** JSON for an inline `<script>`: `</script>` and line separators stay inert. */
function inlineScriptJson(value: unknown): string {
  return JSON.stringify(value)
    .replace(/</g, "\\u003c")
    .replace(/>/g, "\\u003e")
    .replace(/&/g, "\\u0026")
    .replace(/\u2028/g, "\\u2028")
    .replace(/\u2029/g, "\\u2029");
}

export function renderViewerHtml(pages: PageOgData[], options: ResolvedOptions): string {
  const generateOgImage = options.ogImage || options.ssg.generateOgImage;
  const totalWarnings = pages.reduce(
    (sum, p) => sum + p.warnings.filter((w) => w.level === "warning").length,
    0,
  );
  const totalErrors = pages.reduce(
    (sum, p) => sum + p.warnings.filter((w) => w.level === "error").length,
    0,
  );

  return `<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>OG Viewer — ox-content</title>
  <style>
    /*
     * Drawn to match the Ox Content docs: neutral off-black / off-white
     * surfaces, a monochrome accent, no dividing rules, and rounded tiles one
     * step off the page wherever something needs a boundary. Inter and
     * JetBrains Mono are used when installed; nothing is fetched.
     */
    :root {
      --bg: #ffffff;
      --tile: #f6f6f7;
      --text: #18181b;
      --muted: #5f5f67;
      --error: #c8323f;
      --warning: #a16207;
      --success: #15803d;
      --tile-hover: color-mix(in srgb, var(--tile) 86%, var(--text) 4%);
      --tile-edge: inset 0 1px 0 color-mix(in srgb, var(--text) 5%, transparent);
      --hairline: color-mix(in srgb, var(--text) 9%, transparent);
      --radius: 10px;
      --radius-sm: 7px;
      --ease: cubic-bezier(0.2, 0, 0, 1);
      --ease-out: cubic-bezier(0.16, 1, 0.3, 1);
      --sans: "Inter", "Hiragino Sans", "Hiragino Kaku Gothic ProN", "Noto Sans JP", "Segoe UI Variable", system-ui, sans-serif;
      --mono: "JetBrains Mono", "SFMono-Regular", Menlo, Consolas, "Noto Sans Mono CJK JP", monospace;
      color-scheme: light dark;
    }
    @media (prefers-color-scheme: dark) {
      :root {
        --bg: #09090b;
        --tile: #131316;
        --text: #ececef;
        --muted: #8e8e96;
        --error: #ff7b86;
        --warning: #e8c170;
        --success: #7ee2a8;
      }
    }
    * { margin: 0; padding: 0; box-sizing: border-box; }
    html { font-optical-sizing: auto; -webkit-font-smoothing: antialiased; -moz-osx-font-smoothing: grayscale; }
    body { min-height: 100vh; background: var(--bg); color: var(--text); font: 15px/1.6 var(--sans); }
    ::selection { background: color-mix(in srgb, var(--text) 18%, transparent); }
    :focus-visible { outline: 2px solid var(--text); outline-offset: 3px; border-radius: 6px; }
    button, input { font: inherit; color: inherit; }
    .frame { width: 100%; max-width: 1200px; margin: 0 auto; padding-inline: 24px; }
    .header { position: sticky; top: 0; z-index: 2; background: color-mix(in srgb, var(--bg) 78%, transparent); -webkit-backdrop-filter: blur(16px) saturate(140%); backdrop-filter: blur(16px) saturate(140%); }
    .header-inner { display: flex; align-items: center; gap: 10px; min-height: 64px; }
    .header svg { width: 20px; height: 20px; color: var(--muted); flex: none; }
    .header h1 { font-size: 15px; font-weight: 600; letter-spacing: -0.005em; }
    .header h1 span { color: var(--muted); font-weight: 400; }
    .header-actions { margin-left: auto; }
    .btn { padding: 6px 14px; border: 0; border-radius: var(--radius-sm); background: var(--tile); box-shadow: var(--tile-edge); font-size: 13px; font-weight: 500; cursor: pointer; transition: background-color 220ms var(--ease), transform 220ms var(--ease); }
    .btn:hover { background: var(--tile-hover); }
    .btn:disabled { color: var(--muted); cursor: progress; }
    .intro { padding-block: 40px 20px; }
    .intro h2 { font-size: clamp(28px, 3.4vw, 40px); font-weight: 600; line-height: 1.1; letter-spacing: -0.02em; }
    .intro p { margin-top: 10px; max-width: 60ch; color: var(--muted); font-size: 16px; text-wrap: pretty; }
    .summary { display: flex; flex-wrap: wrap; gap: 8px; padding-block: 4px 16px; font-size: 13px; color: var(--muted); font-variant-numeric: tabular-nums; }
    .summary-item { display: inline-flex; align-items: center; gap: 6px; padding: 5px 12px; border-radius: 6px; background: var(--tile); box-shadow: var(--tile-edge); }
    .summary-item strong { color: var(--text); font-weight: 600; }
    .summary-dot { width: 7px; height: 7px; border-radius: 50%; display: inline-block; }
    .dot-error { background: var(--error); }
    .dot-warning { background: var(--warning); }
    .dot-success { background: var(--success); }
    .toolbar { position: sticky; top: 64px; z-index: 1; display: flex; flex-wrap: wrap; gap: 8px; align-items: center; padding-block: 8px 16px; background: color-mix(in srgb, var(--bg) 78%, transparent); -webkit-backdrop-filter: blur(16px) saturate(140%); backdrop-filter: blur(16px) saturate(140%); }
    .seg { display: flex; gap: 2px; padding: 3px; border-radius: var(--radius-sm); background: var(--tile); box-shadow: var(--tile-edge); }
    .filter-btn { padding: 4px 12px; border: 0; border-radius: 5px; background: transparent; color: var(--muted); font-size: 13px; font-weight: 500; cursor: pointer; transition: color 140ms var(--ease), background-color 220ms var(--ease), box-shadow 220ms var(--ease), transform 220ms var(--ease); }
    .filter-btn:hover { color: var(--text); }
    .filter-btn.active { background: var(--bg); color: var(--text); box-shadow: 0 1px 2px rgb(0 0 0 / 0.08), 0 0 0 1px var(--hairline); }
    .search { position: relative; flex: 1; min-width: 220px; }
    .search svg { position: absolute; left: 12px; top: 50%; width: 15px; height: 15px; transform: translateY(-50%); color: var(--muted); pointer-events: none; }
    .search-input { width: 100%; padding: 7px 12px 7px 34px; border: 0; border-radius: var(--radius-sm); background: var(--tile); box-shadow: var(--tile-edge); font-size: 13px; transition: box-shadow 220ms var(--ease); }
    .search-input::placeholder { color: var(--muted); }
    .search-input:focus { outline: none; box-shadow: var(--tile-edge), 0 0 0 2px var(--hairline); }
    .container { display: flex; flex-direction: column; gap: 16px; padding-block: 8px 64px; }
    .card { border-radius: var(--radius); background: var(--tile); box-shadow: var(--tile-edge); padding: 24px; }
    .card-path { font: 12px/1.5 var(--mono); color: var(--muted); margin-bottom: 6px; overflow-wrap: anywhere; }
    .card-title { font-size: 18px; font-weight: 600; line-height: 1.35; letter-spacing: -0.01em; }
    .card-title em { color: var(--error); font-style: normal; font-weight: 500; }
    .card-desc { font-size: 14px; color: var(--muted); margin-top: 4px; text-wrap: pretty; }
    .card-meta { display: flex; gap: 6px; margin-top: 12px; flex-wrap: wrap; align-items: center; }
    .tag { padding: 2px 8px; border-radius: 4px; background: var(--bg); font-size: 12px; color: var(--muted); }
    .card-warnings { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 14px; }
    .warning-item { font-size: 12px; font-weight: 500; padding: 3px 10px; border-radius: 5px; }
    .warning-item.error { background: color-mix(in srgb, var(--error) 14%, transparent); color: var(--error); }
    .warning-item.warning { background: color-mix(in srgb, var(--warning) 16%, transparent); color: var(--warning); }
    .card-previews { display: grid; grid-template-columns: 1fr 1fr; gap: 20px; margin-top: 20px; }
    @media (max-width: 768px) { .frame { padding-inline: 16px; } .card { padding: 18px; } .card-previews { grid-template-columns: 1fr; } .toolbar { top: 64px; } }
    .preview { min-width: 0; }
    .preview-label { margin-bottom: 8px; font-size: 11px; font-weight: 500; color: var(--muted); text-transform: uppercase; letter-spacing: 0.04em; }
    .preview-card { overflow: hidden; border-radius: 8px; background: var(--bg); box-shadow: 0 0 0 1px var(--hairline); }
    .preview-img { width: 100%; aspect-ratio: 1200/630; background: color-mix(in srgb, var(--tile) 55%, var(--bg)); display: flex; align-items: center; justify-content: center; color: var(--muted); font-size: 12px; overflow: hidden; }
    .preview-img img { width: 100%; height: 100%; object-fit: cover; display: block; }
    .preview-body { padding: 10px 14px 12px; }
    .preview-url { font-size: 12px; color: var(--muted); margin-bottom: 2px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
    .preview-title { font-size: 14px; font-weight: 600; line-height: 1.35; display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
    .preview-desc { font-size: 13px; line-height: 1.5; color: var(--muted); margin-top: 2px; display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
    .empty { padding: 72px 24px; border-radius: var(--radius); background: var(--tile); box-shadow: var(--tile-edge); text-align: center; color: var(--muted); }
    @keyframes rise { from { opacity: 0; transform: translateY(10px); } }
    @media (prefers-reduced-motion: no-preference) {
      .btn:active, .filter-btn:active { transform: scale(0.97); transition-duration: 80ms; }
      .intro, .summary, .toolbar { animation: rise 720ms var(--ease-out) both; }
      .summary { animation-delay: 60ms; }
      .toolbar { animation-delay: 120ms; }
      .card { animation: rise 480ms var(--ease-out) both; }
      .card:nth-child(2) { animation-delay: 50ms; }
      .card:nth-child(3) { animation-delay: 100ms; }
      .card:nth-child(n + 4) { animation-delay: 150ms; }
    }
  </style>
</head>
<body>
  <header class="header">
    <div class="frame header-inner">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" aria-hidden="true"><circle cx="12" cy="12" r="10"/><path d="M2 12h20M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"/></svg>
      <h1>OG Viewer <span>/ ox-content</span></h1>
      <div class="header-actions">
        <button class="btn" id="refresh-btn" type="button" onclick="refresh()">Refresh</button>
      </div>
    </div>
  </header>
  <main class="frame">
    <section class="intro">
      <h2>Open Graph preview</h2>
      <p>Every page's title, description and card image as social networks will see them, checked for the problems that make a share look broken.</p>
    </section>
    <div class="summary" id="summary">
      <div class="summary-item"><strong id="s-pages">${pages.length}</strong> pages</div>
      <div class="summary-item"><span class="summary-dot dot-error"></span><strong id="s-errors">${totalErrors}</strong> errors</div>
      <div class="summary-item"><span class="summary-dot dot-warning"></span><strong id="s-warnings">${totalWarnings}</strong> warnings</div>
      <div class="summary-item"><span class="summary-dot ${generateOgImage ? "dot-success" : "dot-warning"}"></span>ogImage <strong>${generateOgImage ? "enabled" : "disabled"}</strong></div>
    </div>
    <div class="toolbar">
      <div class="seg" role="group" aria-label="Filter pages">
        <button class="filter-btn active" type="button" aria-pressed="true" data-filter="all" onclick="setFilter('all')">All</button>
        <button class="filter-btn" type="button" aria-pressed="false" data-filter="warnings" onclick="setFilter('warnings')">Warnings</button>
        <button class="filter-btn" type="button" aria-pressed="false" data-filter="errors" onclick="setFilter('errors')">Errors</button>
      </div>
      <label class="search">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>
        <input class="search-input" type="text" placeholder="Search pages…" aria-label="Search pages" oninput="applyFilters()" id="search-input">
      </label>
    </div>
    <div class="container" id="container"></div>
  </main>

  <script>
    let pages = ${inlineScriptJson(pages)};
    let currentFilter = 'all';

    function setFilter(f) {
      currentFilter = f;
      document.querySelectorAll('.filter-btn').forEach(b => {
        const on = b.dataset.filter === f;
        b.classList.toggle('active', on);
        b.setAttribute('aria-pressed', String(on));
      });
      applyFilters();
    }

    function applyFilters() {
      const q = document.getElementById('search-input').value.toLowerCase();
      const filtered = pages.filter(p => {
        if (currentFilter === 'errors' && !p.warnings.some(w => w.level === 'error')) return false;
        if (currentFilter === 'warnings' && !p.warnings.length) return false;
        if (q && !p.path.toLowerCase().includes(q) && !p.title.toLowerCase().includes(q) && !p.description.toLowerCase().includes(q)) return false;
        return true;
      });
      renderCards(filtered);
    }

    function esc(s) {
      return String(s ?? '').replace(/[&<>"']/g, (ch) =>
        ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[ch]);
    }

    function renderCards(list) {
      const c = document.getElementById('container');
      if (!list.length) {
        c.innerHTML = '<div class="empty">No pages match the current filter.</div>';
        return;
      }
      c.innerHTML = list.map(p => {
        const warnings = p.warnings.map(w =>
          '<div class="warning-item ' + w.level + '">' + (w.level === 'error' ? '\\u2716' : '\\u26A0') + ' ' + esc(w.message) + '</div>'
        ).join('');
        const tags = p.tags.map(t => '<span class="tag">' + esc(t) + '</span>').join('');
        const author = p.author ? '<span class="tag">by ' + esc(p.author) + '</span>' : '';
        const imgHtml = p.ogImageUrl
          ? '<img src="' + esc(p.ogImageUrl) + '" onerror="this.parentNode.innerHTML=\\'No OG image\\'">'
          : 'No OG image';
        const siteHost = ${inlineScriptJson(options.ssg.siteUrl || "example.com")};
        return '<div class="card">'
          + '<div class="card-header">'
          + '<div class="card-path">' + esc(p.path) + ' &rarr; ' + esc(p.urlPath) + '</div>'
          + '<div class="card-title">' + (esc(p.title) || '<em>No title</em>') + '</div>'
          + (p.description ? '<div class="card-desc">' + esc(p.description) + '</div>' : '')
          + (tags || author ? '<div class="card-meta">' + author + tags + '</div>' : '')
          + (warnings ? '<div class="card-warnings">' + warnings + '</div>' : '')
          + '</div>'
          + '<div class="card-previews">'
          + '<div class="preview"><div class="preview-label">X / Twitter · summary_large_image</div><div class="preview-card"><div class="preview-img">' + imgHtml + '</div><div class="preview-body"><div class="preview-url">' + esc(siteHost) + '</div><div class="preview-title">' + esc(p.title) + '</div><div class="preview-desc">' + esc(p.description) + '</div></div></div></div>'
          + '<div class="preview"><div class="preview-label">Facebook · Open Graph</div><div class="preview-card"><div class="preview-img">' + imgHtml + '</div><div class="preview-body"><div class="preview-url">' + esc(siteHost) + '</div><div class="preview-title">' + esc(p.title) + '</div><div class="preview-desc">' + esc(p.description) + '</div></div></div></div>'
          + '</div>'
          + '</div>';
      }).join('');
    }

    async function refresh() {
      const btn = document.getElementById('refresh-btn');
      btn.textContent = 'Refreshing...';
      btn.disabled = true;
      try {
        const res = await fetch('/__og-viewer/api/pages');
        pages = await res.json();
        updateSummary();
        applyFilters();
      } catch(e) {
        console.error('Refresh failed:', e);
      } finally {
        btn.textContent = 'Refresh';
        btn.disabled = false;
      }
    }

    function updateSummary() {
      document.getElementById('s-pages').textContent = pages.length;
      document.getElementById('s-errors').textContent = pages.reduce((s,p) => s + p.warnings.filter(w => w.level === 'error').length, 0);
      document.getElementById('s-warnings').textContent = pages.reduce((s,p) => s + p.warnings.filter(w => w.level === 'warning').length, 0);
    }

    renderCards(pages);
  </script>
</body>
</html>`;
}

// =============================================================================
// Plugin
// =============================================================================

export function createOgViewerPlugin(options: ResolvedOptions): Plugin {
  return {
    name: "ox-content:og-viewer",
    apply: "serve",

    configureServer(server) {
      server.middlewares.use(async (req, res, next) => {
        if (req.url === "/__og-viewer" || req.url === "/__og-viewer/") {
          const root = server.config.root || process.cwd();
          try {
            const pages = await collectPages(options, root);
            const html = renderViewerHtml(pages, options);
            res.setHeader("Content-Type", "text/html; charset=utf-8");
            res.end(html);
          } catch (err) {
            res.statusCode = 500;
            res.end(`OG Viewer error: ${err instanceof Error ? err.message : String(err)}`);
          }
          return;
        }

        if (req.url === "/__og-viewer/api/pages") {
          const root = server.config.root || process.cwd();
          try {
            const pages = await collectPages(options, root);
            res.setHeader("Content-Type", "application/json; charset=utf-8");
            res.end(JSON.stringify(pages));
          } catch (err) {
            res.statusCode = 500;
            res.end(JSON.stringify({ error: String(err) }));
          }
          return;
        }

        next();
      });
    },
  };
}
