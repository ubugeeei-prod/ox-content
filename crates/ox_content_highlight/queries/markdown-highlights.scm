; Highlights for tree-sitter-markdown's block grammar.
;
; Adapted from the query the crate ships (itself from nvim-treesitter), with
; one structural difference: a fenced block is left uncolored. The shipped
; query paints the whole block as a literal and then resets its content with
; `@none`. That reset opens at the same byte as the injected language's first
; token, tree-sitter emits the deeper layer first, and the two runs cross —
; the first keyword of every fence lost its color to the reset, and the
; keyword's color leaked over the rest of the line. A fence's content belongs
; to the language it names, so nothing is painted over it here.

(atx_heading
  (inline) @text.title)

(setext_heading
  (paragraph) @text.title)

[
  (atx_h1_marker)
  (atx_h2_marker)
  (atx_h3_marker)
  (atx_h4_marker)
  (atx_h5_marker)
  (atx_h6_marker)
  (setext_h1_underline)
  (setext_h2_underline)
] @punctuation.special

[
  (link_title)
  (indented_code_block)
] @text.literal

(fenced_code_block_delimiter) @punctuation.delimiter

; The language a fence names.
(info_string) @label

(link_destination) @text.uri

(link_label) @text.reference

[
  (list_marker_plus)
  (list_marker_minus)
  (list_marker_star)
  (list_marker_dot)
  (list_marker_parenthesis)
  (thematic_break)
] @punctuation.special

[
  (block_continuation)
  (block_quote_marker)
] @punctuation.special

(backslash_escape) @string.escape

(task_list_marker_checked) @punctuation.special
(task_list_marker_unchecked) @punctuation.special
(pipe_table_header "|" @punctuation.special)
(pipe_table_row "|" @punctuation.special)
(pipe_table_delimiter_row) @punctuation.special
