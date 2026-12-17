# Ox Content C ABI v1

Each GitHub Release includes an ox-content-ffi zip for Linux x64, macOS arm64
and x64, and Windows x64. Add `include` to the header search path and link
`ox_content_ffi` from `lib`. Windows dynamic consumers link
`ox_content_ffi.dll.lib`. Ship the matching dynamic library with your app.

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
