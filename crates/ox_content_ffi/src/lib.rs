//! Length-delimited C ABI. See include/ox_content.h for the ownership contract.
#![allow(unsafe_code)]

use std::panic::catch_unwind;
use std::{ptr, slice, str};

use ox_content_allocator::Allocator;
use ox_content_mdast::mdast::to_mdast_json;
use ox_content_parser::{Parser, ParserOptions};
use ox_content_renderer::{HtmlRenderer, HtmlRendererOptions};

const INVALID: u32 = 1;
const PARSE_ERROR: u32 = 2;
const PANIC: u32 = 3;
const GFM: u32 = 1;
const RAW: u32 = 2;

#[repr(C)]
pub struct OxBuffer {
    pub data: *const u8,
    pub len: usize,
    pub status: u32,
}

impl OxBuffer {
    fn error(status: u32) -> Self {
        Self { data: ptr::null(), len: 0, status }
    }

    fn owned(text: String) -> Self {
        let bytes = text.into_bytes().into_boxed_slice();
        let len = bytes.len();
        Self { data: Box::into_raw(bytes).cast(), len, status: 0 }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ox_content_abi_version() -> u32 {
    1
}

/// # Safety
/// For nonzero len, data must address len readable, immutable bytes in a
/// single allocation for the duration of the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ox_content_parse(data: *const u8, len: usize, flags: u32) -> OxBuffer {
    // SAFETY: input lifetime and extent are the caller's contract.
    unsafe { convert(data, len, flags, false) }
}

/// # Safety
/// The same input requirements as [ox_content_parse] apply.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ox_content_render(data: *const u8, len: usize, flags: u32) -> OxBuffer {
    // SAFETY: input lifetime and extent are the caller's contract.
    unsafe { convert(data, len, flags, true) }
}

unsafe fn convert(data: *const u8, len: usize, flags: u32, render: bool) -> OxBuffer {
    if flags & !(if render { GFM | RAW } else { GFM }) != 0
        || len > u32::MAX as usize
        || len > isize::MAX as usize
        || (data.is_null() && len != 0)
    {
        return OxBuffer::error(INVALID);
    }
    let bytes = if len == 0 {
        &[]
    } else {
        // SAFETY: checked non-null, nonzero, bounded length. Caller guarantees
        // a single readable allocation with no mutation during conversion.
        unsafe { slice::from_raw_parts(data, len) }
    };
    let Ok(source) = str::from_utf8(bytes) else {
        return OxBuffer::error(INVALID);
    };
    catch_unwind(|| {
        let arena = Allocator::for_source_len(len);
        let options =
            if flags & GFM != 0 { ParserOptions::gfm() } else { ParserOptions::default() };
        let Ok(doc) = Parser::with_options(&arena, source, options).parse() else {
            return OxBuffer::error(PARSE_ERROR);
        };
        OxBuffer::owned(if render {
            HtmlRenderer::with_options(HtmlRendererOptions {
                sanitize: flags & RAW == 0,
                ..Default::default()
            })
            .render(&doc)
        } else {
            to_mdast_json(&doc)
        })
    })
    .unwrap_or_else(|_| OxBuffer::error(PANIC))
}

/// # Safety
/// Pass a buffer returned by this library unchanged, exactly once. No aliases
/// may be read after this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ox_content_free(buffer: OxBuffer) {
    if !buffer.data.is_null() {
        let slice = ptr::slice_from_raw_parts_mut(buffer.data.cast_mut(), buffer.len);
        // SAFETY: only the original Box allocation and exact length are accepted.
        unsafe { drop(Box::from_raw(slice)) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boundary_contract() {
        // SAFETY: all non-null inputs borrow live slices, each result freed once.
        unsafe {
            for buf in [
                ox_content_parse(ptr::null(), 1, 0),
                ox_content_render([255].as_ptr(), 1, 0),
                ox_content_parse(ptr::null(), 0, RAW),
            ] {
                assert_eq!(buf.status, INVALID);
                ox_content_free(buf);
            }
            let buf = ox_content_render(ptr::null(), 0, 0);
            assert_eq!(buf.status, 0);
            assert_eq!(buf.len, 0);
            ox_content_free(buf);
            let input = "# 文\n\n<script>alert(1)</script>\n\nend\0here";
            for buf in [
                ox_content_parse(input.as_ptr(), input.len(), GFM),
                ox_content_render(input.as_ptr(), input.len(), GFM),
            ] {
                assert_eq!(buf.status, 0);
                let s = str::from_utf8(slice::from_raw_parts(buf.data, buf.len)).unwrap();
                assert!(s.contains('文') && s.contains("here"));
                assert!(s.contains("\"root\"") || (s.contains("<h1") && !s.contains("<script>")));
                ox_content_free(buf);
            }
        }
    }
}
