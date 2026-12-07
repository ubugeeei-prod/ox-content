/**
 * A document's component `<script>` block:
 *
 * ```md
 * <script>
 * import Counter from "../components/Counter.vue" with { island: "visible" }
 * </script>
 *
 * ---
 * title: Getting Started
 * ---
 *
 * <Counter />
 * ```
 *
 * The Rust transform turns the block into bare MDX `import` lines. These
 * helpers mirror its detection so the JavaScript side can switch MDX on for a
 * `.md` page that has one, and read frontmatter that follows it.
 *
 * Only a bare `<script>` (or one whose only attribute is `lang`) whose first
 * statement is `import` / `export` counts, at the top of the document or
 * straight after its frontmatter. `<script type="module">`, `<script src>`,
 * and scripts that start with ordinary code stay raw HTML.
 */

const OPENING =
  /^((?:[ \t]*\r?\n)*) {0,3}<script(?:[ \t]+lang=(?:"[A-Za-z0-9]+"|'[A-Za-z0-9]+'|[A-Za-z0-9]+))?[ \t]*>/;
const CLOSE_TAG = "</script>";
const LEADING_TRIVIA = /^(?:\s+|\/\/[^\n]*|\/\*[\s\S]*?\*\/)*/;

interface ComponentScriptRange {
  /** End of the line holding `</script>`, including its line break. */
  end: number;
}

function findComponentScriptAt(source: string, from: number): ComponentScriptRange | null {
  const rest = source.slice(from);
  const opening = OPENING.exec(rest);
  if (!opening) return null;
  const bodyStart = opening[0].length;
  const closeStart = rest.indexOf(CLOSE_TAG, bodyStart);
  if (closeStart < 0) return null;

  const afterClose = closeStart + CLOSE_TAG.length;
  const newline = rest.indexOf("\n", afterClose);
  const lineEnd = newline < 0 ? rest.length : newline + 1;
  if (rest.slice(afterClose, lineEnd).trim() !== "") return null;

  const body = rest.slice(bodyStart, closeStart);
  const firstStatement = body.slice(LEADING_TRIVIA.exec(body)?.[0].length ?? 0);
  if (!/^(?:import|export)(?![\w$])/.test(firstStatement)) return null;

  return { end: from + lineEnd };
}

/** Byte-for-byte the frontmatter split the Rust transform uses. */
function frontmatterEnd(source: string, from: number): number | null {
  const rest = source.slice(from);
  if (!rest.startsWith("---\n") && !rest.startsWith("---\r\n")) return null;
  const close = rest.indexOf("\n---", 3);
  if (close < 0) return null;
  const afterClose = close + "\n---".length;
  const newline = rest.indexOf("\n", afterClose);
  if (newline < 0 || rest.slice(afterClose, newline).trim() !== "") return null;
  return from + newline + 1;
}

function blankLinesEnd(source: string, from: number): number {
  return from + (/^(?:[ \t]*\r?\n)*/.exec(source.slice(from))?.[0].length ?? 0);
}

/** Whether a Markdown source declares its components in a `<script>` block. */
export function hasComponentScript(source: string): boolean {
  if (findComponentScriptAt(source, 0)) return true;
  const afterFrontmatter = frontmatterEnd(source, 0);
  return afterFrontmatter !== null && findComponentScriptAt(source, afterFrontmatter) !== null;
}

/**
 * Moves frontmatter that follows a leading component `<script>` to the top,
 * so code that expects `---` on the first line reads it. Both segments keep
 * their exact text, so everything after them stays at the same offset.
 * Sources without that layout are returned unchanged.
 */
export function hoistFrontmatterAboveComponentScript(source: string): string {
  const script = findComponentScriptAt(source, 0);
  if (!script) return source;
  const start = blankLinesEnd(source, script.end);
  const end = frontmatterEnd(source, start);
  if (end === null) return source;
  return source.slice(start, end) + source.slice(0, start) + source.slice(end);
}
