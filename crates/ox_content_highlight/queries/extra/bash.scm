; Additions to tree-sitter-bash's highlights.

; `$NAME` is one variable; its sigil is not an operator.
(simple_expansion "$" @property)
(special_variable_name) @property

; The delimiters of an expansion open code, the way `${…}` does in a template.
(expansion ["${" "}"] @punctuation.special)
(command_substitution ["$(" ")" "`"] @punctuation.special)
(process_substitution ["<(" ">(" ")"] @punctuation.special)
(arithmetic_expansion ["$((" "))"] @punctuation.special)

(test_command ["[[" "]]" "[" "]"] @punctuation.bracket)
(test_operator) @operator
(number) @number

; The word that opens a here-document and the line that closes it.
(heredoc_start) @label
(heredoc_end) @label

";;" @punctuation.delimiter
(case_item ")" @punctuation.delimiter)

; `-r` is a flag wherever it appears, not only after a command name.
((word) @constant
 (#match? @constant "^-"))
