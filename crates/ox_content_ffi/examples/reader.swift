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
