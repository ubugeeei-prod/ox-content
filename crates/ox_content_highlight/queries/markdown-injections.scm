; Injections for tree-sitter-markdown's block grammar.
;
; Every pattern sets `injection.include-children`, and it is load-bearing.
; Without it the range handed to the injected language has the content
; node's children carved out — and the block grammar tokenizes the inside of
; a code fence, so every `(`, `=` and `;` is a child. The injected parser saw
; `const a   1` with holes where the punctuation was, highlighted the words
; it could still recognise, and left the rest string-colored. It fails
; silently, as a half-highlighted block.

(fenced_code_block
  (info_string (language) @injection.language)
  (code_fence_content) @injection.content
  (#set! injection.include-children))

((html_block) @injection.content
  (#set! injection.language "html")
  (#set! injection.include-children))

((minus_metadata) @injection.content
  (#set! injection.language "yaml")
  (#set! injection.include-children))

((plus_metadata) @injection.content
  (#set! injection.language "toml")
  (#set! injection.include-children))

; The block grammar leaves each run of prose as a single `inline` node, and a
; separate grammar parses what is inside it. Injecting the second into the
; first is what gets emphasis, links and code spans highlighted.
((inline) @injection.content
  (#set! injection.language "markdown_inline")
  (#set! injection.include-children))

((pipe_table_cell) @injection.content
  (#set! injection.language "markdown_inline")
  (#set! injection.include-children))
