; Additions to tree-sitter-javascript's highlights, shared by JavaScript,
; TypeScript and TSX. Appended after the shipped query, so each pattern here
; takes precedence over it.

; A script's interpreter line is not code.
(hash_bang_line) @comment

; `#count` names a field like any other property.
(private_property_identifier) @property

; A regex is one literal. Its slashes are delimiters, not division.
(regex "/" @string.special)

(escape_sequence) @string.escape

; `outer:` and the `continue outer` that names it.
(statement_identifier) @label

((identifier) @constant.builtin
 (#match? @constant.builtin "^(NaN|Infinity|globalThis)$"))

; The braces of `${…}` open an interpolation, not a block.
(template_substitution ["${" "}"] @punctuation.special)

; `@memo`, `@Component({…})` and `@ns.decorator`.
(decorator "@" @attribute)
(decorator (identifier) @attribute)
(decorator (call_expression function: (identifier) @attribute))
(decorator (member_expression property: (property_identifier) @attribute))
(decorator
  (call_expression
    function: (member_expression property: (property_identifier) @attribute)))

; `function*` declares a function too.
(generator_function_declaration name: (identifier) @function)
(generator_function name: (identifier) @function)
