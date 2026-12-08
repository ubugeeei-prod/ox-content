; Additions to tree-sitter-typescript's highlights, for TypeScript and TSX.

; `<T extends U>` brackets its parameters the way `Map<K, V>` brackets its
; arguments; left to the generic rule they would read as comparisons.
(type_parameters ["<" ">"] @punctuation.bracket)

; Every spelling of a built-in type, `void` included.
(predefined_type _ @type.builtin)

; The `?` that marks something optional is not the ternary operator.
(optional_parameter "?" @punctuation.special)
(property_signature "?" @punctuation.special)
(method_signature "?" @punctuation.special)
(method_definition "?" @punctuation.special)
(public_field_definition "?" @punctuation.special)
(optional_type "?" @punctuation.special)
