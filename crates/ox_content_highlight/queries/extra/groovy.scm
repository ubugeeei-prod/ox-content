; Additions to the Java highlights for tree-sitter-groovy, whose grammar is
; derived from tree-sitter-java and which ships no query of its own.

[(line_comment) (block_comment) (shebang)] @comment

(string_literal) @string
(multiline_string_fragment) @string
(string_fragment) @string
(escape_sequence) @string.escape

; `"${version}"` opens an interpolation.
(string_interpolation) @none


; `println "hi"` and `id 'java'` call without parentheses.
(juxt_function_call . (identifier) @function)
(function_definition (identifier) @function)

; `junit: "…"` names an entry.
(map_item . (identifier) @property)
