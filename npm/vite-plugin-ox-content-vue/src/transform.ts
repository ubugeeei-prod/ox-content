/**
 * Markdown to Vue SFC transformation.
 */

import {
  applyIslandSsrHtml,
  discoverDocumentMdxIslands,
  hoistFrontmatterAboveComponentScript,
  renderIslandComponentImports,
  resolveContentRootPath,
  resolveMdxForFilePath,
  transformMarkdown as baseTransformMarkdown,
  type ResolvedDocumentComponentImport,
} from "@ox-content/vite-plugin";
import type { ResolvedVueOptions, VueTransformResult, ComponentIsland } from "./types";

// Regex to match Vue-like component tags in Markdown
const COMPONENT_REGEX = /<([A-Z][a-zA-Z0-9]*)\s*([^>]*?)\s*(?:\/>|>([\s\S]*?)<\/\1>)/g;

// Regex to parse component props
const PROP_REGEX =
  /(?::|v-bind:)?([a-zA-Z0-9-]+)(?:=(?:"([^"]*)"|'([^']*)'|{([^}]*)}|\[([^\]]*)\]))?/g;

const ISLAND_MARKER_PREFIX = "OXCONTENT-ISLAND-";
const ISLAND_MARKER_SUFFIX = "-PLACEHOLDER";

interface Range {
  start: number;
  end: number;
}

/**
 * Options for transformMarkdownWithVue.
 */
interface TransformOptions extends Omit<ResolvedVueOptions, "components"> {
  components: Map<string, string>;
  root?: string;
}

/**
 * Transforms Markdown content with Vue component support.
 */
export async function transformMarkdownWithVue(
  code: string,
  id: string,
  options: TransformOptions,
): Promise<VueTransformResult> {
  const { components } = options;
  const { content: markdownContent, frontmatter } = extractFrontmatter(
    hoistFrontmatterAboveComponentScript(code),
  );
  const mdx = resolveMdxForFilePath(id, options.mdx, code);

  const baseOptions = {
    srcDir: options.srcDir,
    outDir: options.outDir,
    base: options.base,
    extensions: options.extensions,
    mdx,
    ssg: {
      enabled: false,
      extension: ".html",
      clean: false,
      bare: false,
      generateOgImage: false,
      lastUpdated: false,
      pagination: false,
      breadcrumbs: false,
      jsonLd: false,
      readerChrome: false,
      localeSwitcher: false,
      a11y: false,
      pageChrome: false,
    },
    gfm: options.gfm,
    frontmatter: false,
    toc: options.toc,
    tocMaxDepth: options.tocMaxDepth,
    codeAnnotations: options.codeAnnotations,
    footnotes: true,
    tables: true,
    taskLists: true,
    strikethrough: true,
    autolinks: options.autolinks,
    highlight: false,
    mermaid: false,
    ogImage: false,
    ogImageOptions: {
      vuePlugin: "vitejs",
      width: 1200,
      height: 630,
      cache: true,
      concurrency: 1,
    },
    transformers: [],
    docs: false,
    ogViewer: false,
    search: {
      enabled: false,
      limit: 10,
      prefix: true,
      placeholder: "Search...",
      hotkey: "k",
    },
    embeds: options.embeds,
    i18n: false,
  } as unknown as Parameters<typeof baseTransformMarkdown>[2] & {
    codeAnnotations?: TransformOptions["codeAnnotations"];
  };

  if (mdx) {
    const transformed = await baseTransformMarkdown(markdownContent, id, baseOptions);
    const discovered = await discoverDocumentMdxIslands({
      source: markdownContent,
      html: transformed.html,
      components,
      imports: transformed.imports,
      documentPath: id,
      contentRoot: resolveContentRootPath({ srcDir: options.srcDir, root: options.root }),
      srcDir: options.srcDir,
      root: options.root,
    });
    const html = options.renderIsland
      ? await applyIslandSsrHtml(
          transformed.html,
          options.renderIsland,
          id,
          discovered.usedComponents,
        )
      : transformed.html;
    return {
      code: generateVueSFC(
        html,
        discovered.usedComponents,
        discovered.usedComponents,
        frontmatter,
        options,
        id,
        discovered.localBindings,
      ),
      map: null,
      usedComponents: discovered.usedComponents,
      frontmatter,
    };
  }

  const usedComponents: string[] = [];
  const islands: ComponentIsland[] = [];
  let islandIndex = 0;

  const fenceRanges = collectFenceRanges(markdownContent);
  let processedContent = "";
  let lastIndex = 0;
  let match: RegExpExecArray | null;

  COMPONENT_REGEX.lastIndex = 0;
  while ((match = COMPONENT_REGEX.exec(markdownContent)) !== null) {
    const [fullMatch, componentName, propsString, rawIslandContent] = match;
    const matchStart = match.index;
    const matchEnd = matchStart + fullMatch.length;

    // Check if component is registered
    if (!components.has(componentName) || isInRanges(matchStart, matchEnd, fenceRanges)) {
      processedContent += markdownContent.slice(lastIndex, matchEnd);
      lastIndex = matchEnd;
      continue;
    }

    if (!usedComponents.includes(componentName)) {
      usedComponents.push(componentName);
    }

    // Parse props
    const props = parseProps(propsString);

    // Create island placeholder
    const islandId = `ox-island-${islandIndex++}`;
    const islandContent =
      typeof rawIslandContent === "string" ? rawIslandContent.trim() : undefined;
    islands.push({
      name: componentName,
      props,
      position: matchStart,
      id: islandId,
      content: islandContent,
    });

    // Replace component with island marker text
    processedContent += markdownContent.slice(lastIndex, matchStart) + createIslandMarker(islandId);
    lastIndex = matchEnd;
  }
  processedContent += markdownContent.slice(lastIndex);

  const transformed = await baseTransformMarkdown(processedContent, id, baseOptions);

  // Generate Vue SFC code
  const htmlWithIslands = injectIslandMarkers(transformed.html, islands);
  const sfcCode = generateVueSFC(
    htmlWithIslands,
    usedComponents,
    islands,
    frontmatter,
    options,
    id,
  );

  return {
    code: sfcCode,
    map: null,
    usedComponents,
    frontmatter,
  };
}

function createIslandMarker(islandId: string): string {
  return `${ISLAND_MARKER_PREFIX}${islandId}${ISLAND_MARKER_SUFFIX}`;
}

function collectFenceRanges(content: string): Range[] {
  const ranges: Range[] = [];
  let inFence = false;
  let fenceChar = "";
  let fenceLength = 0;
  let fenceStart = 0;
  let pos = 0;

  while (pos < content.length) {
    const lineEnd = content.indexOf("\n", pos);
    const next = lineEnd === -1 ? content.length : lineEnd + 1;
    const line = content.slice(pos, lineEnd === -1 ? content.length : lineEnd);
    const fenceMatch = line.match(/^\s{0,3}([`~]{3,})/);

    if (fenceMatch) {
      const marker = fenceMatch[1];
      if (!inFence) {
        inFence = true;
        fenceChar = marker[0];
        fenceLength = marker.length;
        fenceStart = pos;
      } else if (marker[0] === fenceChar && marker.length >= fenceLength) {
        inFence = false;
        ranges.push({ start: fenceStart, end: next });
        fenceChar = "";
        fenceLength = 0;
      }
    }

    pos = next;
  }

  if (inFence) {
    ranges.push({ start: fenceStart, end: content.length });
  }

  return ranges;
}

function isInRanges(start: number, end: number, ranges: Range[]): boolean {
  for (const range of ranges) {
    if (start < range.end && end > range.start) {
      return true;
    }
  }
  return false;
}

function injectIslandMarkers(html: string, islands: ComponentIsland[]): string {
  let output = html;

  for (const island of islands) {
    const marker = createIslandMarker(island.id);
    const propsAttr =
      Object.keys(island.props).length > 0
        ? ` data-ox-props='${escapeIslandAttr(JSON.stringify(island.props))}'`
        : "";
    const contentAttr = island.content
      ? ` data-ox-content='${escapeIslandAttr(island.content)}'`
      : "";
    const attrs = `data-ox-island="${island.name}"${propsAttr}${contentAttr}`;
    output = output.replaceAll(`<p>${marker}</p>`, `<div ${attrs}></div>`);
    output = output.replaceAll(marker, `<span ${attrs}></span>`);
  }

  return output;
}

/**
 * Extracts frontmatter from Markdown content.
 */
function extractFrontmatter(content: string): {
  content: string;
  frontmatter: Record<string, unknown>;
} {
  const frontmatterRegex = /^---\n([\s\S]*?)\n---\n/;
  const match = frontmatterRegex.exec(content);

  if (!match) {
    return { content, frontmatter: {} };
  }

  const frontmatterStr = match[1];
  const frontmatter: Record<string, unknown> = {};

  // Simple YAML-like parsing
  for (const line of frontmatterStr.split("\n")) {
    const colonIndex = line.indexOf(":");
    if (colonIndex > 0) {
      const key = line.slice(0, colonIndex).trim();
      let value: unknown = line.slice(colonIndex + 1).trim();

      // Try to parse as JSON for complex values
      try {
        value = JSON.parse(value as string);
      } catch {
        // Keep as string if not valid JSON
        // Remove quotes if present
        if (
          typeof value === "string" &&
          ((value.startsWith('"') && value.endsWith('"')) ||
            (value.startsWith("'") && value.endsWith("'")))
        ) {
          value = value.slice(1, -1);
        }
      }

      frontmatter[key] = value;
    }
  }

  return {
    content: content.slice(match[0].length),
    frontmatter,
  };
}

/**
 * Parses component props from a string.
 */
function parseProps(propsString: string): Record<string, unknown> {
  const props: Record<string, unknown> = {};

  if (!propsString) return props;

  let match: RegExpExecArray | null;
  while ((match = PROP_REGEX.exec(propsString)) !== null) {
    const [, name, doubleQuoted, singleQuoted, braceValue, bracketValue] = match;

    if (name) {
      if (doubleQuoted !== undefined) {
        props[name] = doubleQuoted;
      } else if (singleQuoted !== undefined) {
        props[name] = singleQuoted;
      } else if (braceValue !== undefined) {
        // Try to parse as JSON
        try {
          props[name] = JSON.parse(`{${braceValue}}`);
        } catch {
          props[name] = braceValue;
        }
      } else if (bracketValue !== undefined) {
        try {
          props[name] = JSON.parse(`[${bracketValue}]`);
        } catch {
          props[name] = bracketValue;
        }
      } else {
        // Boolean prop
        props[name] = true;
      }
    }
  }

  return props;
}

/**
 * Generates a Vue component as JavaScript module from the processed Markdown.
 */
function generateVueSFC(
  content: string,
  usedComponents: string[],
  _islands: ComponentIsland[] | string[],
  frontmatter: Record<string, unknown>,
  options: TransformOptions,
  id: string,
  localBindings?: ReadonlyMap<string, ResolvedDocumentComponentImport>,
): string {
  const componentImports = renderIslandComponentImports(usedComponents, {
    globalComponents: options.components,
    localBindings,
    documentPath: id,
    root: options.root,
  });

  const componentMap = usedComponents.map((name) => `  ${name},`).join("\n");

  // If no registered islands, generate simpler code without island runtime
  if (usedComponents.length === 0) {
    return `
import { h, ref, defineComponent } from 'vue';

export const frontmatter = ${JSON.stringify(frontmatter)};

const rawHtml = ${JSON.stringify(content)};

export default defineComponent({
  name: 'MarkdownContent',
  setup(_, { expose }) {
    expose({ frontmatter });

    return () =>
      h('div', {
        class: 'ox-content',
        innerHTML: rawHtml,
      });
  },
});
`;
  }

  return `
import { h, ref, onMounted, onBeforeUnmount, defineComponent, render } from 'vue';
import { initIslands, readIslandSlotHtml } from '@ox-content/islands';
${componentImports}

export const frontmatter = ${JSON.stringify(frontmatter)};

const rawHtml = ${JSON.stringify(content)};
const components = {
${componentMap}
};

function createVueHydrate(container) {
  const mountedTargets = [];

  return (element, props) => {
    const componentName = element.dataset.oxIsland;
    const Component = components[componentName];
    if (!Component) return;

    const islandContent = readIslandSlotHtml(element);
    const children = islandContent
      ? { default: () => h('div', { innerHTML: islandContent }) }
      : undefined;

    const vnode = h(Component, props, children);
    render(vnode, element);
    mountedTargets.push(element);

    return () => render(null, element);
  };
}

export default defineComponent({
  name: 'MarkdownContent',
  setup(_, { expose }) {
    const container = ref(null);
    let controller;

    onMounted(() => {
      if (container.value) {
        controller = initIslands(createVueHydrate(container.value), {
          selector: '.ox-content [data-ox-island]',
        });
      }
    });

    onBeforeUnmount(() => {
      if (controller) controller.destroy();
    });

    expose({ frontmatter });

    return () =>
      h('div', {
        class: 'ox-content',
        ref: container,
        innerHTML: rawHtml,
      });
  },
});
`;
}

/** Single-quoted attribute value that decodes back to exactly `value`. */
function escapeIslandAttr(value: string): string {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("'", "&#39;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;");
}
