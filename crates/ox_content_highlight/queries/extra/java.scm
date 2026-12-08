; Additions to tree-sitter-java's highlights.

; `<` and `>` around type parameters and arguments are brackets.
(type_arguments ["<" ">"] @punctuation.bracket)
(type_parameters ["<" ">"] @punctuation.bracket)

; Every primitive is a built-in type, not only the ones spelled as nodes.
[(integral_type) (floating_point_type) (boolean_type) (void_type)] @type.builtin
(integral_type _ @type.builtin)
(floating_point_type _ @type.builtin)

(marker_annotation "@" @attribute)
(annotation "@" @attribute)

(record_declaration name: (identifier) @type)
(formal_parameter name: (identifier) @variable.parameter)
(catch_formal_parameter name: (identifier) @variable.parameter)
(spread_parameter (variable_declarator name: (identifier) @variable.parameter))
(field_access field: (identifier) @property)
