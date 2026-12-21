import { describe, expect, it } from "vite-plus/test";
import { transformAllPlugins, type TransformAllOptions } from "./index";

const quiet: TransformAllOptions = {
  tabs: false,
  youtube: false,
  github: false,
  ogp: false,
  mermaid: false,
};

/**
 * `transformAllPlugins` forwards media options by name. Loom, asciinema, Figma,
 * note and Google Slides were accepted by its type but never forwarded, so
 * enabling them through this entry point left the raw tags in the page.
 */
describe("transformAllPlugins media options", () => {
  it("renders every catalog provider it accepts", async () => {
    const cases: [string, string, TransformAllOptions, string?][] = [
      ["loom", "https://www.loom.com/share/abcdef1234567890", { loom: true }],
      ["asciinema", "https://asciinema.org/a/569727", { asciinema: true }],
      ["figma", "https://www.figma.com/design/AbC123xyz/Design", { figma: true }],
      ["note", "https://note.com/someone/n/nabcdef123456", { note: true }, "ox-ogp-card--note"],
      [
        "googleslides",
        "https://docs.google.com/presentation/d/1AbC_defGHI/edit",
        { googleSlides: true },
      ],
    ];
    for (const [tag, url, options, marker = `ox-provider-card--${tag}`] of cases) {
      const out = await transformAllPlugins(`<${tag} url="${url}"></${tag}>`, {
        ...quiet,
        ...options,
      });
      expect(out, `${tag} did not render`).toContain(marker);
    }
  });
});
