; Additions to tree-sitter-make's highlights.

; `$@`, `$<` and `$^` each name one variable.
(automatic_variable) @constant.builtin
(automatic_variable _ @constant.builtin)
