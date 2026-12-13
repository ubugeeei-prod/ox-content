import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { delimiter, join } from "node:path";
import { pathToFileURL } from "node:url";
import docsOgTemplate from "../../docs/theme/og.ts";

const root = process.cwd();
const temporary = mkdtempSync(join(tmpdir(), "ox-content-browsers-"));
const env = { ...process.env };

function run(command: string, args: string[], cwd = root): void {
  const result = spawnSync(command, args, { cwd, env, stdio: "inherit" });
  if (result.error) throw result.error;
  if (result.status !== 0) throw new Error(`${command} exited with status ${result.status}`);
}

function prepareLinuxLibraries(): void {
  // Workers Builds runs without root or sudo. Let apt resolve the browser's
  // dependencies, then extract its signed repository packages into a private
  // directory; never modify the image's package database or system libraries.
  const lists = join(temporary, "lists");
  const cache = join(temporary, "cache");
  const downloads = join(temporary, "downloads");
  const libraries = join(temporary, "runtime");
  const configuration = join(temporary, "apt.conf.d");
  for (const directory of [
    join(lists, "partial"),
    join(cache, "archives/partial"),
    downloads,
    configuration,
  ]) {
    mkdirSync(directory, { recursive: true });
  }
  const aptConfig = join(temporary, "apt.conf");
  // Image-specific apt hooks may clean /var/cache/apt; keep those outside this
  // private operation while retaining the system sources and trusted keys.
  writeFileSync(
    aptConfig,
    `Dir::Etc::Parts "${configuration}";
Dir::Etc::main "/dev/null";
Dir::State::Lists "${lists}";
Dir::Cache "${cache}";
Dir::Log "${temporary}";
Debug::NoLocking "true";
APT::Get::Upgrade "false";
APT::Update::Error-Mode "any";
`,
  );
  env.APT_CONFIG = aptConfig;
  env.LC_ALL = "C";
  run("apt-get", ["update"]);

  const probe = spawnSync(
    "vp",
    [
      "exec",
      "--filter",
      "@ox-content/vite-plugin",
      "--",
      "playwright",
      "install-deps",
      "--dry-run",
      "chromium",
    ],
    { cwd: root, env, encoding: "utf8" },
  );
  if (probe.error) throw probe.error;
  const output = `${probe.stdout}\n${probe.stderr}`;
  const missing = /Missing system dependencies \(\d+\):\n((?:  [a-z0-9][a-z0-9+.:-]*\n?)+)/.exec(
    output,
  );
  if (probe.status !== 0 && !missing) throw new Error(output);
  const packages = missing?.[1].trim().split(/\s+/) ?? [];
  // Playwright can launch without any Japanese glyphs. Always unpack a local
  // face, even when the image already provides every browser dependency.
  if (!packages.includes("fonts-noto-cjk")) packages.push("fonts-noto-cjk");
  console.log(`Preparing ${packages.length} browser runtime packages without root.`);

  run("apt-get", ["download", ...packages], downloads);
  for (const archive of readdirSync(downloads).filter((name) => name.endsWith(".deb"))) {
    run("dpkg-deb", ["--extract", join(downloads, archive), libraries]);
  }
  const searchPaths: string[] = [];
  for (const base of [join(libraries, "usr/lib"), join(libraries, "lib")]) {
    searchPaths.push(base);
    try {
      for (const entry of readdirSync(base)) {
        if (entry.endsWith("-linux-gnu")) searchPaths.unshift(join(base, entry));
      }
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
    }
  }
  env.LD_LIBRARY_PATH = [...searchPaths, env.LD_LIBRARY_PATH].filter(Boolean).join(delimiter);
  const fontConfig = join(temporary, "fonts.conf");
  writeFileSync(
    fontConfig,
    `<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">
<fontconfig>
  <include ignore_missing="yes">/etc/fonts/fonts.conf</include>
  <dir>${join(libraries, "usr/share/fonts")}</dir>
  <cachedir>${join(temporary, "font-cache")}</cachedir>
</fontconfig>
`,
  );
  env.FONTCONFIG_FILE = fontConfig;
  delete env.APT_CONFIG;
  delete env.LC_ALL;
}

try {
  if (process.platform === "linux") prepareLinuxLibraries();
  for (const args of [
    ["playwright", "install", "chromium"],
    ["puppeteer", "browsers", "install", "chrome-headless-shell"],
  ]) {
    run("vp", ["exec", "--filter", "@ox-content/vite-plugin", "--", ...args]);
  }

  // Fail before the Rust build if either real rendering path cannot start.
  // Otherwise Mermaid can silently publish a raw code block in place of a SVG.
  const require = createRequire(join(root, "npm/vite-plugin-ox-content/package.json"));
  const { chromium } = require("playwright");
  const browser = await chromium.launch({ env, args: ["--no-sandbox"] });
  try {
    const page = await browser.newPage();
    // Exercise the docs card with Google Fonts unavailable. Checking the actual
    // font used by Chromium catches missing glyphs even when a screenshot succeeds.
    await page.context().setOffline(true);
    const title = "日本語のテスト";
    await page.setContent(docsOgTemplate({ title }));
    if (process.platform === "linux") {
      const session = await page.context().newCDPSession(page);
      await session.send("DOM.enable");
      await session.send("CSS.enable");
      const { root } = await session.send("DOM.getDocument");
      const { nodeId } = await session.send("DOM.querySelector", {
        nodeId: root.nodeId,
        selector: "h1",
      });
      const { fonts } = await session.send("CSS.getPlatformFontsForNode", { nodeId });
      if (
        !fonts.some(
          (font: { familyName: string; glyphCount: number }) =>
            font.familyName === "Noto Sans CJK JP" && font.glyphCount === title.length,
        )
      ) {
        throw new Error("Japanese OG font check failed: " + JSON.stringify(fonts));
      }
    }
    await page.screenshot();
  } finally {
    await browser.close();
  }
  // Puppeteer reads the environment at launch, including the private libraries.
  Object.assign(process.env, env);
  const renderer = await import(
    pathToFileURL(join(root, "npm/vite-plugin-ox-content/bin/mermaid-render.mjs")).href
  );
  const svg: string = await renderer.render("graph LR; A-->B", {
    browser: { args: ["--no-sandbox", "--disable-setuid-sandbox"] },
  });
  if (!svg.includes("<svg")) throw new Error("Mermaid browser check produced no SVG");
  console.log("Playwright screenshots and Mermaid SVG rendering both passed.");

  if (!process.argv.includes("--check-only")) run("vp", ["run", "deploy#docs:build"]);
} finally {
  rmSync(temporary, { recursive: true, force: true });
}
