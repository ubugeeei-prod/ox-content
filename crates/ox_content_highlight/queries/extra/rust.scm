; Additions to tree-sitter-rust's highlights.

; The shipped query lists "all-caps is a constant" before "capitalized is a
; constructor", and the later pattern wins. A capitalized identifier names a
; type or a variant either way.
((identifier) @type
 (#match? @type "^[A-Z]"))
((identifier) @constant
 (#match? @constant "^[A-Z][A-Z\\d_]+$"))

; `$x:expr` declares a macro parameter.
(metavariable) @variable.parameter

; `n @ 1..=9` binds; left alone the `@` is the only bare symbol on the line.
(captured_pattern "@" @operator)
