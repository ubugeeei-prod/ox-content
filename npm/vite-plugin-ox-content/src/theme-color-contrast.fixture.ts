/**
 * Color math for the theme-color contrast tests: enough to resolve the values
 * a generated scheme contains and to measure one against another.
 */

export type Rgb = [number, number, number];

/** A resolved color and how opaque it is. */
export interface Paint {
  rgb: Rgb;
  alpha: number;
}

function hexChannels(hex: string): Rgb {
  const value = hex.replace("#", "");
  return [0, 2, 4].map((at) => Number.parseInt(value.slice(at, at + 2), 16)) as Rgb;
}

/** Resolves `#rrggbb`, `#rrggbbaa` and the `color-mix()` forms schemes emit. */
export function parsePaint(value: string): Paint | undefined {
  const text = value.trim();
  if (/^#[0-9a-f]{6}$/i.test(text)) {
    return { rgb: hexChannels(text), alpha: 1 };
  }
  if (/^#[0-9a-f]{8}$/i.test(text)) {
    return { rgb: hexChannels(text), alpha: Number.parseInt(text.slice(7, 9), 16) / 255 };
  }
  const mix = /^color-mix\(in srgb, (#[0-9a-f]{6}) (\d+)%, (#[0-9a-f]{6}|transparent)\)$/i.exec(
    text,
  );
  if (!mix) {
    return undefined;
  }
  const share = Number(mix[2]) / 100;
  if (mix[3] === "transparent") {
    return { rgb: hexChannels(mix[1]), alpha: share };
  }
  const from = hexChannels(mix[1]);
  const into = hexChannels(mix[3]);
  return {
    rgb: from.map((channel, index) => channel * share + into[index] * (1 - share)) as Rgb,
    alpha: 1,
  };
}

/** `paint` as it looks over an opaque `surface`. */
export function over(paint: Paint, surface: Rgb): Rgb {
  return paint.rgb.map(
    (channel, index) => channel * paint.alpha + surface[index] * (1 - paint.alpha),
  ) as Rgb;
}

function linear(channel: number): number {
  const value = channel / 255;
  return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
}

function luminance(rgb: Rgb): number {
  const [red, green, blue] = rgb.map(linear);
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
}

/** The WCAG 2.x contrast ratio between two opaque colors. */
export function contrastRatio(a: Rgb, b: Rgb): number {
  const [light, dark] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (light + 0.05) / (dark + 0.05);
}

/** OKLab hue in degrees and chroma, for telling a shade from a different color. */
export function hueAndChroma(rgb: Rgb): { hue: number; chroma: number } {
  const [red, green, blue] = rgb.map(linear);
  const l = Math.cbrt(0.4122214708 * red + 0.5363325363 * green + 0.0514459929 * blue);
  const m = Math.cbrt(0.2119034982 * red + 0.6806995451 * green + 0.1073969566 * blue);
  const s = Math.cbrt(0.0883024619 * red + 0.2817188376 * green + 0.6299787005 * blue);
  const a = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
  const b = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
  return { hue: (Math.atan2(b, a) * 180) / Math.PI, chroma: Math.hypot(a, b) };
}

/** The washes an annotated code line is painted with. */
export const LINE_WASHES = [
  "color-code-line-highlight",
  "color-code-line-warning",
  "color-code-line-error",
  "color-code-line-add",
  "color-code-line-remove",
  "color-code-line-focus",
] as const;

/**
 * Every surface code can be painted on in one mode of a scheme: the code
 * surface itself, then that surface under each line wash.
 */
export function codeSurfaces(
  codeBackground: string,
  tokens: Record<string, string>,
): { name: string; rgb: Rgb }[] {
  const base = parsePaint(codeBackground);
  if (!base) {
    throw new Error(`unreadable code background: ${codeBackground}`);
  }
  const surfaces = [{ name: "code surface", rgb: base.rgb }];
  for (const wash of LINE_WASHES) {
    const paint = parsePaint(tokens[wash] ?? "");
    if (!paint) {
      throw new Error(`unreadable ${wash}: ${tokens[wash]}`);
    }
    surfaces.push({ name: wash, rgb: over(paint, base.rgb) });
  }
  return surfaces;
}

/** The lowest contrast `value` has across `surfaces`, and where. */
export function lowestContrast(
  value: string,
  surfaces: { name: string; rgb: Rgb }[],
): { ratio: number; surface: string } | undefined {
  const paint = parsePaint(value);
  if (!paint) {
    return undefined;
  }
  let lowest: { ratio: number; surface: string } | undefined;
  for (const surface of surfaces) {
    const ratio = contrastRatio(over(paint, surfaces[0].rgb), surface.rgb);
    if (!lowest || ratio < lowest.ratio) {
      lowest = { ratio, surface: surface.name };
    }
  }
  return lowest;
}
