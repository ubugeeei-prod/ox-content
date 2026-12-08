; Additions to tree-sitter-ruby's highlights.

(global_variable) @property

; A regex is one literal, delimiters and flags included.
(regex "/" @string.special)

; `rescue Error => e` binds a variable; it does not call a method.
(exception_variable (identifier) @_variable)
