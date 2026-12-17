const std = @import("std");
const ox = @cImport(@cInclude("ox_content.h"));

pub fn main() !void {
    const source = "# Zig";
    const result = ox.ox_content_render(source.ptr, source.len, ox.OX_GFM);
    defer ox.ox_content_free(result);
    if (result.status != ox.OX_OK) return error.RenderFailed;
    const html = result.data[0..result.len];
    if (!std.mem.startsWith(u8, html, "<h1")) return error.ExpectedHeading;
    std.debug.print("{s}", .{html});
}
