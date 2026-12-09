; Additions to tree-sitter-elm's highlights, whose captures follow TextMate's
; scope names rather than tree-sitter's.

(import) @keyword
(module_declaration name: (upper_case_qid) @module)
(import_clause moduleName: (upper_case_qid) @module)

; A constructor names a value of its type.
(union_variant name: (upper_case_identifier) @type)
(union_pattern constructor: (upper_case_qid) @type)
(value_expr name: (upper_case_qid) @type)

; `update msg model =` names a function, then its parameters.
(function_declaration_left) @_declaration
(function_declaration_left . (lower_case_identifier) @function)
(function_declaration_left pattern: (lower_pattern (lower_case_identifier) @variable.parameter))

(field name: (lower_case_identifier) @property)
(field_type name: (lower_case_identifier) @property)
(field_access_expr (lower_case_identifier) @property)

(char_constant_expr) @string
(operator_identifier) @operator
