; Highlights for tree-sitter-perl, which gates its own query out of the crate.

(comments) @comment
(pod_statement) @comment
(data_not_for_compiler) @comment

[(string_single_quoted) (string_double_quoted) (string_q_quoted) (string_qq_quoted)
 (backtick_quoted) (command_qx_quoted) (word_list_qw) (heredoc_body_statement)] @string
(escape_sequence) @string.escape
(interpolation) @none

[(pattern_matcher) (pattern_matcher_m) (regex_pattern_qr) (substitution_pattern_s)
 (transliteration_tr_or_y)] @string.regexp

[(integer) (floating_point) (scientific_notation) (hexadecimal) (octal)] @number
[(true) (false)] @boolean
(special_literal) @constant.builtin

[(scalar_variable) (array_variable) (hash_variable) (package_variable)
 (special_scalar_variable) (hash_access_variable) (array_access_variable)] @property

(package_name) @module
(module_name) @module

(function_definition name: (identifier) @function)
(call_expression_with_bareword function_name: (identifier) @function)
(method_invocation function_name: (identifier) @function.method)

; `name => 1` names a hash key; it does not call a function.
(array (call_expression_with_bareword function_name: (identifier) @property) . (fat_comma))

(fat_comma) @operator
(arrow_operator) @operator
(loop_control_keyword) @keyword
(label) @label
(heredoc_start_identifier) @label
(heredoc_end_identifier) @label
