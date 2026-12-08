; Additions to tree-sitter-swift's highlights.

; `<` and `>` around generic parameters are brackets.
(type_parameters ["<" ">"] @punctuation.bracket)
(type_parameter (type_identifier) @type)

; The grammar parses `defer { … }` as a call to `defer`.
((simple_identifier) @keyword
 (#eq? @keyword "defer"))

; `$0`, `$1`: a closure's implicit parameters.
((simple_identifier) @variable.parameter
 (#match? @variable.parameter "^\\$\\d+$"))

(import_declaration (identifier) @module)
