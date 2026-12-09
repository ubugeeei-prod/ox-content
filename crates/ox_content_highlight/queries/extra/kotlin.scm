; Additions to the Kotlin highlights.

; `<` and `>` around type parameters and arguments are brackets.
(type_arguments ["<" ">"] @punctuation.bracket)
(type_parameters ["<" ">"] @punctuation.bracket)

; The grammar reads a bare `continue`, `break` or `null` in statement position
; as an identifier.
((identifier) @keyword
 (#any-of? @keyword "continue" "break" "return"))
((identifier) @constant.builtin
 (#any-of? @constant.builtin "null" "true" "false"))

; `list.size.toInt()` calls a method.
(call_expression
  (navigation_expression (identifier) @function.method .))

(interpolation ["${" "}"] @punctuation.special)
(escape_sequence) @string.escape
