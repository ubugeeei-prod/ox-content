//! Length-delimited C ABI. See include/ox_content.h for the ownership contract.
#![allow(unsafe_code)]

mod search;
mod sessions;
mod transform;
pub use search::*;
pub use sessions::*;
pub use transform::*;

use std::panic::{AssertUnwindSafe, catch_unwind};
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
    // SAFETY: caller provides a valid input slice for this call.
    let Some(source) = (unsafe { input(data, len) }) else { return OxBuffer::error(INVALID) };
    if flags & !(if render { GFM | RAW } else { GFM }) != 0 {
        return OxBuffer::error(INVALID);
    }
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

unsafe fn input<'a>(data: *const u8, len: usize) -> Option<&'a str> {
    if len == 0 {
        return Some("");
    }
    if data.is_null() || len > u32::MAX as usize || len > isize::MAX as usize {
        return None;
    }
    // SAFETY: caller guarantees that this immutable allocation lives for 'a.
    str::from_utf8(unsafe { slice::from_raw_parts(data, len) }).ok()
}

fn checked(f: impl FnOnce() -> Result<String, u32>) -> OxBuffer {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(text)) => OxBuffer::owned(text),
        Ok(Err(status)) => OxBuffer::error(status),
        Err(_) => OxBuffer::error(PANIC),
    }
}

fn handle<T>(f: impl FnOnce() -> Option<T>) -> *mut T {
    catch_unwind(AssertUnwindSafe(f))
        .ok()
        .flatten()
        .map_or(ptr::null_mut(), |v| Box::into_raw(Box::new(v)))
}

fn options(flags: u32) -> Option<(ParserOptions, HtmlRendererOptions)> {
    if flags & !(GFM | RAW) != 0 {
        return None;
    }
    Some((
        if flags & GFM != 0 { ParserOptions::gfm() } else { ParserOptions::default() },
        HtmlRendererOptions { sanitize: flags & RAW == 0, ..Default::default() },
    ))
}

macro_rules! release_handle {
    ($name:ident,$ty:ty) => {
        /// # Safety
        /// Pass null or a live matching handle exactly once with exclusive access.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(p: *mut $ty) {
            if !p.is_null() {
                // SAFETY: caller transfers sole ownership of a Box allocated by handle().
                unsafe { drop(Box::from_raw(p)) };
            }
        }
    };
}
pub(crate) use release_handle;

#[cfg(test)]
mod tests;
