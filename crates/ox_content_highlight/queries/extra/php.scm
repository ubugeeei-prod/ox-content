; Additions to tree-sitter-php's highlights.

; `$name` is one variable. The shipped query paints its sigil as an operator
; and leaves the name plain.
"$" @_sigil
(simple_parameter name: (variable_name) @variable.parameter)
(variadic_parameter name: (variable_name) @variable.parameter)
(property_promotion_parameter name: (variable_name) @variable.parameter)
((variable_name) @variable.builtin
 (#eq? @variable.builtin "$this"))

(attribute_list) @attribute
(class_declaration name: (name) @type)
(interface_declaration name: (name) @type)
(enum_declaration name: (name) @type)
(trait_declaration name: (name) @type)
(base_clause (name) @type)
(class_interface_clause (name) @type)
(named_type (name) @type)

; Every primitive is a built-in type.
(primitive_type) @type.builtin
(primitive_type _ @type.builtin)

(escape_sequence) @string.escape
