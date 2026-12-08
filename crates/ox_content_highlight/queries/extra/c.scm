; Additions to tree-sitter-c's highlights, shared by C, C++ and GLSL.

; A parameter is named at any depth of pointer.
(parameter_declaration declarator: (identifier) @variable.parameter)
(parameter_declaration
  declarator: (pointer_declarator declarator: (identifier) @variable.parameter))
(parameter_declaration
  declarator: (pointer_declarator
    declarator: (pointer_declarator declarator: (identifier) @variable.parameter)))
(parameter_declaration
  declarator: (array_declarator declarator: (identifier) @variable.parameter))

[(true) (false)] @boolean
