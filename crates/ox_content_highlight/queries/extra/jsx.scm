; Additions for the grammars that parse JSX: JavaScript and TSX.

; `key={value}` is markup: the `=` separates, it does not assign.
(jsx_attribute "=" @punctuation.delimiter)
(html_character_reference) @string.escape
