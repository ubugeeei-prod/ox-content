; Additions to tree-sitter-go's highlights.

(package_clause (package_identifier) @module)
(import_spec name: (package_identifier) @module)

(parameter_declaration name: (identifier) @variable.parameter)
(variadic_parameter_declaration name: (identifier) @variable.parameter)

(const_spec name: (identifier) @constant)
(label_name) @label
