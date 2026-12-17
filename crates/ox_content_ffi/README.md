# Ox Content C ABI v1

Each GitHub Release includes an ox-content-ffi zip for Linux x64, macOS arm64
and x64, and Windows x64. Add `include` to the header search path and link
`ox_content_ffi` from `lib`. Windows dynamic consumers link
`ox_content_ffi.dll.lib`. Ship the matching dynamic library with your app.

On macOS, use the `-rpath.zip` downloads for v3.16.0. The dylib uses
`@rpath/libox_content_ffi.dylib`. For an executable next to the unpacked
`lib` directory, link with `-Llib -lox_content_ffi -Wl,-rpath,@executable_path/lib`.
For an app bundle, copy the dylib to `Contents/Frameworks` and use
`@executable_path/../Frameworks` as a runpath search path.

Pass UTF-8 bytes and a byte count. Check `status` before reading the returned
bytes. Copy the result before calling `ox_content_free` exactly once. No
terminator is required or returned. Each call owns its own arena and output.

```c
#include "ox_content.h"
#include <stdio.h>

int main(void) {
    const uint8_t source[] = "# Heading";
    OxBuffer result = ox_content_render(source, sizeof(source) - 1, OX_GFM);
    if (result.status == OX_OK) fwrite(result.data, 1, result.len, stdout);
    ox_content_free(result);
    return result.status != OX_OK;
}
```

Use `ox_content_parse` for MDAST JSON. HTML rendering enables sanitization
by default. Only use `OX_ALLOW_RAW_HTML` with trusted Markdown. See the
header and Swift, Go and Zig examples for details.

From the repository root run `cargo build --profile ffi -p ox_content_ffi`,
then `sh crates/ox_content_ffi/examples/smoke.sh` with Swift, Go and Zig installed.
Use the ffi profile for unwind handling. Abort-on-panic builds cannot return
OX_PANIC. Invalid pointers and double frees are outside the ABI contract.

## Persistent handles

Constructors return null on failure. Serialize access to each handle. Free
each handle once with its matching destructor. Output buffers remain valid
after a handle is changed or freed. Discard the handle after a panic.

- `ox_content_prepare` splits frontmatter and content. `ox_content_transform`
  returns JSON containing sanitized HTML, frontmatter, a nested table of
  contents and diagnostics. Check the errors array for transform diagnostics.
- `ox_content_editor_new` holds Markdown and rendered HTML. Use
  `ox_content_editor_source` and `ox_content_editor_html` for snapshots.
  Pass a half-open UTF-8 byte range to `ox_content_editor_replace`. On success
  splice the returned replacement into the **previous HTML** at the returned
  byte range. Free the replacement with `ox_content_free`. A structural edit
  can replace the full HTML. Invalid ranges leave both snapshots unchanged.
- `ox_content_stream_new` creates a streaming renderer. For each complete
  UTF-8 chunk passed to `ox_content_stream_append`, append deltaHtml to the
  stable region and replace the provisional region with pendingHtml. Set
  final_chunk to 1 to finish. Reset explicitly with `ox_content_stream_reset`
  or append again after finishing.
- `ox_content_index_build` indexes a JSON array such as
  `[{"id":"guide","url":"/guide","source":"# Guide"}]`.
  Call `ox_content_search` repeatedly with a result limit and optional
  OX_SEARCH_PREFIX and OX_SEARCH_FUZZY flags. The JSON array includes
  titles, URLs and scores. Save with `ox_content_index_json` and restore
  with `ox_content_index_load`.
