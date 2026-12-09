; Additions to tree-sitter-python's highlights.

; The shipped query colors no parameter at all.
(parameters (identifier) @variable.parameter)
(parameters (typed_parameter . (identifier) @variable.parameter))
(parameters (default_parameter name: (identifier) @variable.parameter))
(parameters (typed_default_parameter name: (identifier) @variable.parameter))
(parameters (list_splat_pattern (identifier) @variable.parameter))
(parameters (dictionary_splat_pattern (identifier) @variable.parameter))
(parameters (typed_parameter (list_splat_pattern (identifier) @variable.parameter)))
(parameters (typed_parameter (dictionary_splat_pattern (identifier) @variable.parameter)))
(lambda_parameters (identifier) @variable.parameter)
(lambda_parameters (default_parameter name: (identifier) @variable.parameter))
(lambda_parameters (list_splat_pattern (identifier) @variable.parameter))
(lambda_parameters (dictionary_splat_pattern (identifier) @variable.parameter))

; `field(default_factory=list)` names a parameter of the callee.
(keyword_argument name: (identifier) @variable.parameter)

; The receiver, by the convention every Python reader knows.
((identifier) @variable.builtin
 (#match? @variable.builtin "^(self|cls)$"))

; The braces of `{value!r:>3}` open an interpolation.
(interpolation ["{" "}"] @punctuation.special)
(type_conversion) @string.special
(format_specifier) @string.special
(escape_interpolation) @string.escape
