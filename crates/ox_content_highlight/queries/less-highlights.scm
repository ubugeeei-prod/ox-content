; Highlights for tree-sitter-less.
;
; The crate's own query leaves variables, property names and numbers plain.
; Less shares its node names with tree-sitter-css, so this follows the CSS
; mapping: a selector is what a rule is about, a property is what it sets.

[(comment) (js_comment)] @comment

[(tag_name) (nesting_selector) (universal_selector)] @tag

(attribute_selector (plain_value) @string)
(attribute_name) @attribute

(class_name) @selector
(id_name) @selector
(class_selector "." @selector)
(id_selector "#" @selector)
(pseudo_element_selector (tag_name) @selector)
(keyframes_name) @selector

(namespace_name) @property
(property_name) @property
(feature_name) @property
(function_name) @function

["@media" "@import" "@charset" "@namespace" "@supports" "@keyframes" "@plugin" ":extend"] @keyword
[(at_keyword) (to) (from) (important)] @keyword

(string_value) @string
(integer_value) @number
(float_value) @number
(unit) @number
(color_value) @number
(color_value "#" @number)

; `@brand` where it is used, and where `@brand: …` declares it.
(variable) @variable.parameter
((property_name) @variable.parameter
 (#match? @variable.parameter "^@"))
