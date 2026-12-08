; Injections for tree-sitter-astro-next.
;
; The crate's own query hands every expression to TypeScript. An expression
; in an Astro template is allowed to contain markup — `{posts.map((post) =>
; <li>{post}</li>)}` — so those go to TSX instead.

(frontmatter
  (frontmatter_js_block) @injection.content
  (#set! injection.language "typescript"))

(script_element
  (raw_text) @injection.content
  (#set! injection.language "typescript"))

(style_element
  (raw_text) @injection.content
  (#set! injection.language "css"))

(attribute_interpolation
  (attribute_js_expr) @injection.content
  (#set! injection.language "tsx")
  (#set! injection.combined))

(html_interpolation
  (permissible_text) @injection.content
  (#set! injection.language "tsx")
  (#set! injection.combined))
