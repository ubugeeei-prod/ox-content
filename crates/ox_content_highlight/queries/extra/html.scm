; Additions to tree-sitter-html's highlights.

; The quotes are part of the value they delimit; left alone they render at
; the foreground color around a string-colored word.
(quoted_attribute_value) @string

; `key="value"` is markup: the `=` separates, it does not assign.
(attribute "=" @punctuation.delimiter)

(entity) @string.escape
