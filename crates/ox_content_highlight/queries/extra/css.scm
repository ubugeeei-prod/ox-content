; Additions to tree-sitter-css's highlights.
;
; The shipped query paints selectors, property names and values alike, which
; leaves a stylesheet one color. These separate what a rule is about (its
; selector) from what it sets (its properties).

(class_selector (class_name) @selector)
(id_selector (id_name) @selector)
(id_selector "#" @selector)
(class_selector "." @selector)
(pseudo_class_selector (class_name) @selector)
(pseudo_element_selector (tag_name) @selector)
(keyframes_name) @selector

; A hex color is one literal, `#` included.
(color_value) @number
(color_value "#" @number)

; `var(--brand)` names the same custom property `--brand: …` declared.
((plain_value) @property
 (#match? @property "^--"))
