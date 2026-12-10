; Additions for the grammars that parse JSX: JavaScript and TSX.

; `key={value}` is markup: the `=` separates, it does not assign.
(jsx_attribute "=" @punctuation.delimiter)
(html_character_reference) @string.escape

; An element's name is a tag, as it is in HTML, whatever case it starts with.
; Left to the JavaScript patterns, `<Counter>` was a constructor and `<div>`
; a variable, so the same element changed color between an MDX block's HTML
; and JSX parts and between a component and the element it wraps.
(jsx_opening_element name: (_) @tag)
(jsx_closing_element name: (_) @tag)
(jsx_self_closing_element name: (_) @tag)
(jsx_opening_element name: (member_expression object: (_) @tag property: (_) @tag))
(jsx_closing_element name: (member_expression object: (_) @tag property: (_) @tag))
(jsx_self_closing_element name: (member_expression object: (_) @tag property: (_) @tag))
