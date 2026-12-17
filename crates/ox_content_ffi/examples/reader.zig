const std = @import("std");
const ox = @cImport(@cInclude("ox_content.h"));

pub fn main() !void {
    const source = "# Zig";
    const result = ox.ox_content_render(source.ptr, source.len, ox.OX_GFM);
    defer ox.ox_content_free(result);
    if (result.status != ox.OX_OK) return error.RenderFailed;
    const html = result.data[0..result.len];
    if (!std.mem.startsWith(u8, html, "<h1")) return error.ExpectedHeading;
    const stream = ox.ox_content_stream_new(0) orelse return error.NoStream;
    defer ox.ox_content_stream_free(stream);
    const delta = ox.ox_content_stream_append(stream, source.ptr, source.len, 1);
    defer ox.ox_content_free(delta);
    if (delta.status != ox.OX_OK or delta.len == 0) return error.StreamFailed;
    std.debug.print("{s}", .{html});
}
