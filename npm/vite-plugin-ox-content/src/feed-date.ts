import type { ParsedDate } from "./feed-format";
import { importNapiModuleSync } from "./napi";

/**
 * Parse a feed date: epoch seconds, epoch milliseconds, or a civil date-time
 * with an optional zone offset.
 *
 * The rule lives in Rust (`ox_content_ssg::parse_date`) so the feeds the Vite
 * plugin writes and the ones the native SSG writes agree on what a date is.
 */
/**
 * Sort comparator for "newest first, undated last". Two undated items compare
 * equal (0) so the caller's tie-break decides, where subtracting two
 * `-Infinity` placeholders gave `NaN` and silently skipped it.
 */
export function newestFirst(left: number | undefined, right: number | undefined): number {
  if (left === right) {
    return 0;
  }
  if (left === undefined) {
    return 1;
  }
  if (right === undefined) {
    return -1;
  }
  return right - left;
}

export function parseDate(value: string | undefined): ParsedDate | undefined {
  const parsed = importNapiModuleSync().parseFeedDate(value);
  if (!parsed) {
    return undefined;
  }
  return {
    unix: parsed.unix,
    year: parsed.year,
    month: parsed.month,
    day: parsed.day,
    hour: parsed.hour,
    minute: parsed.minute,
    second: parsed.second,
  };
}
