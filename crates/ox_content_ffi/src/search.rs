use super::*;
use ox_content_search::{
    SearchIndex, SearchIndexBuilder, SearchOptions, extract_search_document_from_source,
};

pub struct OxIndex(SearchIndex);

#[derive(serde::Deserialize)]
struct Document {
    id: String,
    url: String,
    source: String,
}

/// # Safety
/// Input follows ox_content_parse. Destroy the returned handle once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ox_content_index_build(
    data: *const u8,
    len: usize,
    flags: u32,
) -> *mut OxIndex {
    handle(|| {
        if flags & !GFM != 0 {
            return None;
        }
        // SAFETY: borrowed only while decoding.
        let docs: Vec<Document> = serde_json::from_str(unsafe { input(data, len) }?).ok()?;
        let mut builder = SearchIndexBuilder::new();
        let (parser, _) = options(flags)?;
        for d in docs {
            builder.add_document(extract_search_document_from_source(
                &d.source,
                d.id,
                d.url,
                parser.clone(),
            ));
        }
        Some(OxIndex(builder.build()))
    })
}

/// # Safety
/// Input follows ox_content_parse. Destroy the returned handle once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ox_content_index_load(data: *const u8, len: usize) -> *mut OxIndex {
    handle(|| {
        // SAFETY: borrowed only while decoding.
        let index = SearchIndex::from_json(unsafe { input(data, len) }?).ok()?;
        if index.doc_count != index.len()
            || index.index.values().flatten().any(|p| p.doc_idx >= index.len())
        {
            return None;
        }
        Some(OxIndex(index))
    })
}

/// # Safety
/// Pass a live index.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ox_content_index_json(index: *const OxIndex) -> OxBuffer {
    // SAFETY: index remains live during serialization.
    checked(|| Ok(unsafe { index.as_ref() }.ok_or(INVALID)?.0.to_json_compact()))
}

/// # Safety
/// Pass a live index and readable query as for ox_content_parse.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ox_content_search(
    index: *const OxIndex,
    data: *const u8,
    len: usize,
    limit: usize,
    flags: u32,
) -> OxBuffer {
    checked(|| {
        if flags & !3 != 0 {
            return Err(INVALID);
        }
        // SAFETY: index and input are borrowed only for this call.
        let (index, text) = unsafe { (index.as_ref(), input(data, len)) };
        let index = &index.ok_or(INVALID)?.0;
        let opts = SearchOptions {
            limit: limit.min(index.len()),
            prefix: flags & 1 != 0,
            fuzzy: flags & 2 != 0,
            ..Default::default()
        };
        serde_json::to_string(&index.search(text.ok_or(INVALID)?, &opts)).map_err(|_| PARSE_ERROR)
    })
}
release_handle!(ox_content_index_free, OxIndex);
