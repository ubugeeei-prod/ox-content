; Additions to tree-sitter-powershell's highlights.

; The shipped query leaves every `$variable` plain.
(variable) @property
(command_parameter) @attribute
(hash_literal_expression "@{" @punctuation.bracket)
(key_expression (simple_name) @property)

; `1..3` is a range of numbers, not a command.
(range_expression) @_range
