use super::*;
use ox_content_incremental::{
    EditError, EditableMarkdown, IncrementalHtmlRenderer, IncrementalRenderOptions,
};
use serde_json::json;

pub struct OxEditor(EditableMarkdown);
pub struct OxStream(IncrementalHtmlRenderer);

#[repr(C)]
pub struct OxPatch {
    pub start: usize,
    pub end: usize,
    pub replacement: OxBuffer,
}

/// # Safety
/// Input follows ox_content_parse. Destroy the returned handle once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ox_content_editor_new(
    data: *const u8,
    len: usize,
    flags: u32,
) -> *mut OxEditor {
    handle(|| {
        let (p, r) = options(flags)?;
        // SAFETY: input is borrowed only during the call.
        let text = unsafe { input(data, len) }?;
        EditableMarkdown::with_options(text.to_owned(), p, r).ok().map(OxEditor)
    })
}

/// # Safety
/// Pass a live, exclusively borrowed editor and disjoint readable input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ox_content_editor_replace(
    editor: *mut OxEditor,
    start: usize,
    end: usize,
    data: *const u8,
    len: usize,
) -> OxPatch {
    let mut range = 0..0;
    let replacement = checked(|| {
        // SAFETY: the editor is exclusive and input is disjoint for this call.
        let (editor, text) = unsafe { (editor.as_mut(), input(data, len)) };
        let doc = &mut editor.ok_or(INVALID)?.0;
        let text = text.ok_or(INVALID)?;
        let removed = doc.source().get(start..end).ok_or(INVALID)?.len();
        let size = (doc.source().len() - removed).checked_add(len).ok_or(INVALID)?;
        if size > u32::MAX as usize || size > isize::MAX as usize {
            return Err(INVALID);
        }
        let patch = doc.replace(start..end, text).map_err(|e| match e {
            EditError::InvalidRange => INVALID,
            EditError::Parse(_) => PARSE_ERROR,
        })?;
        range = patch.range;
        Ok(patch.replacement.to_owned())
    });
    OxPatch { start: range.start, end: range.end, replacement }
}

/// # Safety
/// Pass a live editor without concurrent mutation.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ox_content_editor_html(editor: *const OxEditor) -> OxBuffer {
    // SAFETY: read-only borrow for the call.
    checked(|| Ok(unsafe { editor.as_ref() }.ok_or(INVALID)?.0.html().to_owned()))
}

/// # Safety
/// Pass a live editor without concurrent mutation.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ox_content_editor_source(editor: *const OxEditor) -> OxBuffer {
    // SAFETY: read-only borrow for the call.
    checked(|| Ok(unsafe { editor.as_ref() }.ok_or(INVALID)?.0.source().to_owned()))
}
release_handle!(ox_content_editor_free, OxEditor);

#[unsafe(no_mangle)]
pub extern "C" fn ox_content_stream_new(flags: u32) -> *mut OxStream {
    handle(|| {
        let (p, r) = options(flags)?;
        Some(OxStream(IncrementalHtmlRenderer::with_options(p, r)))
    })
}

/// # Safety
/// Pass a live, exclusively borrowed stream and disjoint readable input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ox_content_stream_append(
    stream: *mut OxStream,
    data: *const u8,
    len: usize,
    final_chunk: u32,
) -> OxBuffer {
    checked(|| {
        if final_chunk > 1 {
            return Err(INVALID);
        }
        // SAFETY: stream is exclusive and input remains immutable until return.
        let (stream, text) = unsafe { (stream.as_mut(), input(data, len)) };
        let stream = &mut stream.ok_or(INVALID)?.0;
        if stream.pending_markdown().len().saturating_add(len) > u32::MAX as usize {
            return Err(INVALID);
        }
        let result = stream
            .append(
                text.ok_or(INVALID)?,
                IncrementalRenderOptions { is_final: final_chunk == 1, ..Default::default() },
            )
            .map_err(|_| PARSE_ERROR)?;
        Ok(json!({"deltaHtml":result.delta_html,"pendingHtml":result.pending_html,"totalBytes":result.total_bytes,"isFinal":result.is_final}).to_string())
    })
}

/// # Safety
/// Pass a live, exclusively borrowed stream.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ox_content_stream_reset(stream: *mut OxStream) -> u32 {
    // SAFETY: exclusive access for the call.
    let Some(stream) = (unsafe { stream.as_mut() }) else {
        return INVALID;
    };
    catch_unwind(AssertUnwindSafe(|| stream.0.reset())).map_or(PANIC, |()| 0)
}
release_handle!(ox_content_stream_free, OxStream);
