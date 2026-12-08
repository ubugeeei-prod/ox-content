; Additions to tree-sitter-xml's highlights.

; `key="value"` is markup: the `=` separates, it does not assign.
(Attribute "=" @punctuation.delimiter)

; `&amp;` is one reference.
(EntityRef) @string.escape
(EntityRef _ @string.escape)
