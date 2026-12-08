; Additions to tree-sitter-c-sharp's highlights.

; `<` and `>` around type parameters and arguments are brackets.
(type_argument_list ["<" ">"] @punctuation.bracket)
(type_parameter_list ["<" ">"] @punctuation.bracket)

(parameter name: (identifier) @variable.parameter)
(parameter_list name: (identifier) @variable.parameter)
(property_declaration name: (identifier) @property)

; `value.Length` reads a member; `Task.Delay(…)` still calls one.
(member_access_expression name: (identifier) @property)
(invocation_expression
  function: (member_access_expression name: (identifier) @function.method))

; `{total:N0}` inside `$"…"` is code, then a format.
(interpolation) @none
(interpolation_brace) @punctuation.special
(interpolation_start) @string
(interpolation_format_clause) @string.special
