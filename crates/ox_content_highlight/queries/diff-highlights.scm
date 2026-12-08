; Highlights for tree-sitter-diff.
;
; The crate's own query paints an added line with `@string` and a removed one
; with `@keyword`, which is green and red in exactly the palettes where
; strings are green and keywords red. These name what the lines are, so a
; color scheme can say what an addition looks like.

[(addition) (new_file)] @diff.plus
[(deletion) (old_file)] @diff.minus

(location) @diff.delta
(command) @keyword
(commit) @constant
(index) @comment
(similarity) @comment
(file_change) @comment
(binary_change) @comment
