#!/bin/sh
set -eu
cd "$(dirname "$0")/../../.."
lib="$PWD/target/${1:-ffi}"
unset DYLD_LIBRARY_PATH
export LD_LIBRARY_PATH="$lib"
cd crates/ox_content_ffi
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
swiftc -I include -L "$lib" -lox_content_ffi -Xlinker -rpath -Xlinker "$lib" examples/reader.swift -o "$out/reader"
"$out/reader"
CGO_ENABLED=1 CGO_CFLAGS="-I$PWD/include" CGO_LDFLAGS="-L$lib -lox_content_ffi -Wl,-rpath,$lib" go run examples/reader.go
zig run -lc -I include -L "$lib" -lox_content_ffi -rpath "$lib" examples/reader.zig
