# Incremental Markdown

Use `IncrementalHtmlRenderer` for append-only streams. For editing, keep an
`EditableMarkdown` and apply its patches to the previous UTF-8 HTML.

```rust
use ox_content_incremental::EditableMarkdown;
use ox_content_parser::ParserOptions;

let mut doc = EditableMarkdown::new("First\n\nSecond".into(), ParserOptions::gfm())?;
let mut html = doc.html().to_owned();
let patch = doc.replace(7..13, "Updated **text**")?;
html.replace_range(patch.range, patch.replacement);
assert_eq!(html, doc.html());
# Ok::<(), Box<dyn std::error::Error>>(())
```

Both ranges are half-open byte offsets. Insert with an empty range and delete
with an empty replacement. Invalid UTF-8 boundaries and parse failures leave
the document unchanged. The editor reparses isolated single-line paragraphs
locally when safe. Structural changes and global references can replace the
entire HTML. Source and output buffers are contiguous, so length changes may
move the remaining bytes.
