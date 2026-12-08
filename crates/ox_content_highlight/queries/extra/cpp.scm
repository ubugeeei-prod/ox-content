; Additions to tree-sitter-cpp's highlights.

; `<` and `>` around template parameters and arguments are brackets.
(template_parameter_list ["<" ">"] @punctuation.bracket)
(template_argument_list ["<" ">"] @punctuation.bracket)

(parameter_declaration
  declarator: (reference_declarator (identifier) @variable.parameter))
(optional_parameter_declaration declarator: (identifier) @variable.parameter)

(attribute_declaration) @attribute
(destructor_name (identifier) @function)
(operator_name) @function
