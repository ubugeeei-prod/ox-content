import type {
  MaybePromise,
  OxContentCustomHostRenderContext,
  OxContentCustomHostRenderResult,
  OxContentCustomHostRoutesContext,
} from "./custom-host-types";

export type OxContentFileRouteParams = Record<string, string>;

export interface OxContentCustomHostPagesOptions {
  /** Pages directory relative to the Vite root, for example `src/pages`. */
  dir: string;
  /**
   * `"all"` (default) makes every script file a page, so `about.ts` and
   * `about/index.ts` both route to `/about/`. `"index"` only routes `index.*`
   * files and treats other script files as colocated modules.
   */
  entries?: "all" | "index";
  /** Script extensions that mark page entries. Defaults to `.ts`, `.mts`, `.js`, `.mjs`. */
  extensions?: readonly string[];
  /**
   * Return `false` to skip a file. Receives the path relative to `dir` with `/`
   * separators. Paths with a `_` or `.` prefixed segment are always skipped.
   */
  filter?: (filePath: string) => boolean;
}

export interface OxContentFileRouteEntry<
  Params extends OxContentFileRouteParams = OxContentFileRouteParams,
  Props = unknown,
> {
  params: Params;
  props?: Props;
}

export interface OxContentFilePageRenderContext<
  Params extends OxContentFileRouteParams = OxContentFileRouteParams,
  Props = unknown,
> extends OxContentCustomHostRenderContext {
  /** Public URL pathname of this page, including the Vite base. */
  pathname: string;
  /** Output file relative to `outDir`, such as `blog/hello/index.html`. */
  outputPath: string;
  params: Params;
  props: Props;
}

export type OxContentFilePageGetStaticPaths<
  Params extends OxContentFileRouteParams = OxContentFileRouteParams,
  Props = unknown,
> = (
  context: OxContentCustomHostRoutesContext,
) => MaybePromise<readonly OxContentFileRouteEntry<Params, Props>[]>;

export type OxContentFilePageRender<
  Params extends OxContentFileRouteParams = OxContentFileRouteParams,
  Props = unknown,
> = (
  context: OxContentFilePageRenderContext<Params, Props>,
  entry: { params: Params; props: Props },
) => MaybePromise<OxContentCustomHostRenderResult | Response | string | undefined | void>;

/**
 * Exports of a page file. `render` may also be the default export. Dynamic
 * pages (`[slug].ts`, `[...rest].ts`) must export `getStaticPaths`.
 */
export interface OxContentFilePageModule<
  Params extends OxContentFileRouteParams = OxContentFileRouteParams,
  Props = unknown,
> {
  getStaticPaths?: OxContentFilePageGetStaticPaths<Params, Props>;
  render?: OxContentFilePageRender<Params, Props>;
  default?: OxContentFilePageRender<Params, Props>;
}
