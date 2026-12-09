; Additions to tree-sitter-lua's highlights.

; A script's interpreter line is not code.
(hash_bang_line) @comment

; The braces of a table are brackets, not a constructor call.
(table_constructor ["{" "}"] @punctuation.bracket)

; `<const>` and `<close>`.
(attribute ["<" ">"] @punctuation.bracket)
