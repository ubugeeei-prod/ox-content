import { readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { beforeAll, describe, expect, it } from "vite-plus/test";
import { codeSurfaces, lowestContrast } from "./theme-color-contrast.fixture";
import type { ThemeConfig } from "./theme";

const packageRoot = join(dirname(fileURLToPath(import.meta.url)), "..");
const schemesRoot = join(packageRoot, "../theme-color");

/** WCAG 2.x level AA for body-sized text. */
const AA = 4.5;

type Scheme = { label: string; theme: ThemeConfig };

/** Every exported scheme. The packages are read at once: one after another is slow enough to time out on a busy runner. */
async function loadSchemes(): Promise<Scheme[]> {
  const packages = readdirSync(schemesRoot, { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .map((entry) => entry.name)
    .sort();
  const modules = await Promise.all(
    packages.map(async (name) => {
      const source = join(schemesRoot, name, "src/index.ts");
      return [
        name,
        (await import(pathToFileURL(source).href)) as Record<string, ThemeConfig>,
      ] as const;
    }),
  );
  return modules.flatMap(([name, module]) =>
    Object.entries(module)
      .filter(([exportName]) => exportName !== "default")
      .map(([exportName, theme]) => ({ label: `${name}/${exportName}`, theme })),
  );
}

describe("theme-color syntax contrast", () => {
  let schemes: Scheme[] = [];
  beforeAll(async () => {
    schemes = await loadSchemes();
  }, 120_000);

  // A reader does not choose a site's color scheme, and a comment in a code
  // sample is often the explanation. Every syntax color therefore has to
  // read wherever it can be painted: on the code surface, and on that
  // surface under each wash an annotated line gets.
  it("keeps every syntax color at AA on the code surface and under every line wash", () => {
    expect(schemes.length).toBeGreaterThan(60);

    const failures: string[] = [];
    for (const { label, theme } of schemes) {
      const modes = [
        { mode: "light", colors: theme.colors, tokens: theme.tokens },
        { mode: "dark", colors: theme.darkColors, tokens: theme.darkTokens },
      ];
      for (const { mode, colors, tokens } of modes) {
        expect(colors?.codeBackground, `${label} ${mode} codeBackground`).toBeTruthy();
        expect(tokens, `${label} ${mode} tokens`).toBeTruthy();
        const surfaces = codeSurfaces(colors!.codeBackground!, tokens!);
        const syntax = Object.entries(tokens!).filter(
          ([name]) => name.startsWith("syntax-") && name !== "syntax-background",
        );
        expect(syntax.length, `${label} ${mode}`).toBeGreaterThanOrEqual(10);
        for (const [name, value] of syntax) {
          const lowest = lowestContrast(value, surfaces);
          if (!lowest) {
            failures.push(`${label} ${mode} ${name}: unreadable value ${value}`);
          } else if (lowest.ratio < AA) {
            failures.push(
              `${label} ${mode} ${name} ${value}: ${lowest.ratio.toFixed(2)}:1 on ${lowest.surface}`,
            );
          }
        }
      }
    }
    expect(failures).toEqual([]);
  });

  it("gives every scheme the colors a diff is painted with", () => {
    expect(schemes.length).toBeGreaterThan(60);
    for (const { label, theme } of schemes) {
      for (const tokens of [theme.tokens, theme.darkTokens]) {
        expect(tokens?.["syntax-token-inserted"], `${label} inserted`).toBeTruthy();
        expect(tokens?.["syntax-token-deleted"], `${label} deleted`).toBeTruthy();
      }
    }
  });
});
