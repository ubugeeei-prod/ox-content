; Highlights for tree-sitter-gdscript, which ships no query of its own.

(comment) @comment

[(string) (string_name) (node_path)] @string
(get_node) @string.special
(escape_sequence) @string.escape
[(integer) (float)] @number
[(true) (false) (null)] @constant.builtin

(annotation "@" @attribute)
(annotation (identifier) @attribute)

(class_name_statement (name) @type)
(class_definition (name) @type)
(extends_statement (type) @type)
(type) @type
(enum_definition (name) @type)
(enumerator left: (identifier) @constant)
(const_statement (name) @constant)
(signal_statement (name) @function)

(function_definition (name) @function)
(constructor_definition "_init" @function)
(call (identifier) @function)
(attribute_call (identifier) @function.method)
(base_call (identifier) @function)

(parameters (identifier) @variable.parameter)
(typed_parameter . (identifier) @variable.parameter)
(default_parameter . (identifier) @variable.parameter)
(typed_default_parameter . (identifier) @variable.parameter)

(attribute (identifier) (identifier) @property)

((identifier) @variable.builtin
 (#eq? @variable.builtin "self"))
((identifier) @constant
 (#match? @constant "^[A-Z][A-Z0-9_]+$"))

[(static_keyword) (remote_keyword)] @keyword
