import OxContent

let markdown = Array("# Swift".utf8)
let result = markdown.withUnsafeBufferPointer {
    ox_content_render($0.baseAddress, $0.count, 0)
}
defer { ox_content_free(result) }
precondition(result.status == OX_OK)
let html = String(decoding: UnsafeBufferPointer(start: result.data, count: result.len), as: UTF8.self)
precondition(html.contains("<h1"))
print(html)

let editor = markdown.withUnsafeBufferPointer {
    ox_content_editor_new($0.baseAddress, $0.count, 0)
}!
defer { ox_content_editor_free(editor) }
let patch = Array("文".utf8).withUnsafeBufferPointer {
    ox_content_editor_replace(editor, 2, markdown.count, $0.baseAddress, $0.count)
}
defer { ox_content_free(patch.replacement) }
precondition(patch.replacement.status == OX_OK)
let updated = ox_content_editor_html(editor)
defer { ox_content_free(updated) }
precondition(updated.status == OX_OK)
precondition(String(decoding: UnsafeBufferPointer(start: updated.data, count: updated.len), as: UTF8.self).contains("文"))
