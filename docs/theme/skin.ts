import { readFileSync } from "node:fs";

/** Stylesheets that make up the docs skin, in cascade order. */
const SKIN_SHEETS = ["chrome", "landing", "type", "motion"] as const;

/** The docs skin CSS, appended after the theme's own styles. */
export const docsSkinCss = SKIN_SHEETS.map((sheet) =>
  readFileSync(new URL(`./${sheet}.css`, import.meta.url), "utf8"),
).join("\n");
