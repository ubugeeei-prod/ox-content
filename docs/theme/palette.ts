import type { ThemeConfig, ThemeColors, ThemeTokens } from "@ox-content/vite-plugin";

/**
 * Ox Content's own docs palette: neutral off-black / off-white surfaces and a
 * monochrome accent (ink on paper, paper on ink), so the logo's blue is the
 * only hue on the page. Layout-level styling (seamless chrome, tiles, the
 * landing-page bento) lives in `chrome.css` and `landing.css`.
 *
 * Derivation mirrors `tools/theme-generator/src/color_tokens.rs`, so the docs
 * stay on the same token contract as the published `@ox-content/theme-color-*`
 * packages — only the 15 seed colors below are hand-picked.
 */
interface Seed {
  bg: string;
  bgAlt: string;
  text: string;
  muted: string;
  border: string;
  primary: string;
  primaryHover: string;
  /** `primary` adjusted to ≥ 4.5:1 on `bg` when used as body-size ink. */
  primaryInk: string;
  codeBg: string;
  codeText: string;
  red: string;
  green: string;
  yellow: string;
  blue: string;
  magenta: string;
  cyan: string;
}

const light: Seed = {
  bg: "#ffffff",
  bgAlt: "#f6f6f7",
  text: "#18181b",
  muted: "#5f5f67",
  border: "#ececee",
  primary: "#18181b",
  primaryHover: "#3f3f46",
  primaryInk: "#18181b",
  codeBg: "#111113",
  codeText: "#e8e8eb",
  red: "#c8323f",
  green: "#15803d",
  yellow: "#a16207",
  blue: "#2563eb",
  magenta: "#7c3aed",
  cyan: "#0e7490",
};

const dark: Seed = {
  bg: "#09090b",
  bgAlt: "#131316",
  text: "#ececef",
  muted: "#8e8e96",
  border: "#1c1c1f",
  primary: "#fafafa",
  primaryHover: "#d4d4d8",
  primaryInk: "#fafafa",
  codeBg: "#0e0e10",
  codeText: "#e8e8eb",
  red: "#ff7b86",
  green: "#7ee2a8",
  yellow: "#e8c170",
  blue: "#82b4ff",
  magenta: "#c4a3ff",
  cyan: "#6fe3f0",
};

const mix = (color: string, percent: number) =>
  `color-mix(in srgb, ${color} ${percent}%, transparent)`;
const mixInto = (color: string, percent: number, base: string) =>
  `color-mix(in srgb, ${color} ${percent}%, ${base})`;
const rgb = (hex: string) =>
  [1, 3, 5].map((offset) => Number.parseInt(hex.slice(offset, offset + 2), 16)).join(", ");

function colorsOf(seed: Seed): ThemeColors {
  return {
    primary: seed.primary,
    primaryHover: seed.primaryHover,
    background: seed.bg,
    backgroundAlt: seed.bgAlt,
    text: seed.text,
    textMuted: seed.muted,
    border: seed.border,
    codeBackground: seed.codeBg,
    codeBackgroundTop: seed.codeBg,
    codeText: seed.codeText,
  };
}

/**
 * Code blocks are dark in both modes, so syntax colors always come from the
 * dark seed — the same "most legible palette on code-bg" rule the generator uses.
 */
function tokensOf(seed: Seed, mode: "light" | "dark"): ThemeTokens {
  const code = dark;
  return {
    // Code blocks are dark in both modes, so line markers tint with the code
    // text rather than `primary` (which is near-black in light mode).
    "color-code-line-highlight": mix(seed.codeText, 10),
    "color-code-line-warning": mix(seed.yellow, 14),
    "color-code-line-warning-border": seed.yellow,
    "color-code-line-error": mix(seed.red, 14),
    "color-code-line-error-border": seed.red,
    "color-code-line-add": mix(seed.green, 12),
    "color-code-line-add-border": seed.green,
    "color-code-line-remove": mix(seed.red, 12),
    "color-code-line-remove-border": seed.red,
    "color-code-line-focus": mix(seed.codeText, 10),
    "color-code-line-dim": mode === "dark" ? "0.35" : "0.45",
    "color-code-title-bg": mixInto(seed.codeBg, 92, seed.codeText),
    "color-code-title-text": mixInto(seed.codeText, 88, seed.codeBg),
    "color-code-title-border": mix(seed.codeText, 16),
    "color-code-line-number": mix(seed.codeText, 40),
    "color-code-frame-border": mode === "dark" ? mix(seed.border, 92) : seed.codeBg,
    "color-backdrop": mode === "dark" ? "rgba(4, 4, 5, 0.66)" : "rgba(24, 24, 27, 0.42)",
    "surface-glass": mixInto(seed.bgAlt, 62, seed.bg),
    "surface-line": mixInto(seed.border, 72, seed.bg),
    "brand-violet": seed.magenta,
    "brand-cyan": seed.cyan,
    "brand-lime": seed.green,
    "brand-coral": seed.red,
    "brand-navy": mixInto(seed.text, 70, seed.bg),
    "brand-violet-rgb": rgb(seed.magenta),
    "brand-cyan-rgb": rgb(seed.cyan),
    "brand-lime-rgb": rgb(seed.green),
    "brand-coral-rgb": rgb(seed.red),
    "accent-a": seed.primary,
    "accent-b": seed.magenta,
    "accent-c": seed.cyan,
    "accent-warm": seed.yellow,
    "accent-cool": seed.blue,
    "accent-a-ink": seed.primaryInk,
    "accent-b-ink": seed.magenta,
    "accent-c-ink": seed.cyan,
    "accent-warm-ink": seed.yellow,
    "accent-cool-ink": seed.blue,
    "accent-coral-ink": seed.red,
    // Callout / container accents: keep them off the blue family.
    "color-tip": seed.green,
    "color-info": seed.muted,
    "color-warning": seed.yellow,
    "color-danger": seed.red,
    "syntax-foreground": seed.codeText,
    "syntax-background": seed.codeBg,
    // Every syntax color reads at WCAG AA on the code surface and under each
    // line wash above; a comment mixed any thinner falls short on a marked line.
    "syntax-token-comment": mixInto(seed.codeText, 64, seed.codeBg),
    "syntax-token-punctuation": mixInto(seed.codeText, 76, seed.codeBg),
    "syntax-token-keyword": code.magenta,
    "syntax-token-string": code.green,
    "syntax-token-string-expression": code.green,
    "syntax-token-constant": code.yellow,
    "syntax-token-function": code.blue,
    "syntax-token-parameter": code.red,
    "syntax-token-link": code.cyan,
    "syntax-token-inserted": code.green,
    "syntax-token-deleted": code.red,
  };
}

export const docsPalette: ThemeConfig = {
  name: "ox-content-docs",
  colors: colorsOf(light),
  darkColors: colorsOf(dark),
  tokens: tokensOf(light, "light"),
  darkTokens: tokensOf(dark, "dark"),
};

/** `<meta name="theme-color">` values that match the page background. */
export const docsThemeColor = { light: light.bg, dark: dark.bg } as const;
