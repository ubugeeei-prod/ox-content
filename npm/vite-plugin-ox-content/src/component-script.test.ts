import { describe, expect, it } from "vite-plus/test";
import { hasComponentScript, hoistFrontmatterAboveComponentScript } from "./component-script";
import { resolveMdxForFilePath } from "./markdown";

const SCRIPT_FIRST = [
  "<script>",
  'import Counter from "../components/Counter.vue" with { island: "visible" }',
  "</script>",
  "",
  "---",
  "title: Getting Started",
  "---",
  "",
  "# Getting Started",
  "",
].join("\n");

describe("component <script>", () => {
  it("is recognised before or after the frontmatter", () => {
    expect(hasComponentScript(SCRIPT_FIRST)).toBe(true);
    expect(
      hasComponentScript(
        "---\ntitle: T\n---\n<script lang=\"ts\">\n// c\nimport A from './A.vue'\n</script>\n",
      ),
    ).toBe(true);
  });

  it("leaves runtime scripts alone", () => {
    for (const source of [
      "<script type=\"module\">\nimport x from './x.js'\n</script>\n",
      '<script src="./x.js"></script>\n',
      "<script>\nconsole.log('runtime')\n</script>\n",
      "    <script>\nimport x from './x'\n</script>\n",
      "Intro\n\n<script>\nimport x from './x'\n</script>\n",
    ]) {
      expect(hasComponentScript(source), source).toBe(false);
    }
  });

  it("moves following frontmatter to the top without moving the body", () => {
    const hoisted = hoistFrontmatterAboveComponentScript(SCRIPT_FIRST);
    const body = SCRIPT_FIRST.indexOf("# Getting Started");

    expect(hoisted).toHaveLength(SCRIPT_FIRST.length);
    expect(hoisted.startsWith("---\ntitle: Getting Started\n---\n<script>")).toBe(true);
    expect(hoisted.slice(body)).toBe(SCRIPT_FIRST.slice(body));
    expect(hoistFrontmatterAboveComponentScript("# Plain\n")).toBe("# Plain\n");
  });

  it("turns MDX on for a .md page that has one, unless configured off", () => {
    expect(resolveMdxForFilePath("/docs/page.md", undefined, SCRIPT_FIRST)).toBe(true);
    expect(resolveMdxForFilePath("/docs/page.md", false, SCRIPT_FIRST)).toBe(false);
    expect(resolveMdxForFilePath("/docs/page.md", undefined, "# Plain\n")).toBe(false);
    expect(resolveMdxForFilePath("/docs/page.md")).toBe(false);
  });
});
