use super::*;
use ox_content_transform::{
    SanitizeOptions, TocEntry, TransformOptions,
    transformer::{MarkdownTransformer, parse_frontmatter},
};
use serde_json::{Value, json};

fn toc(entries: &[TocEntry]) -> Vec<Value> {
    entries
        .iter()
        .map(|e| json!({"depth":e.depth,"text":e.text,"slug":e.slug,"children":toc(&e.children)}))
        .collect()
}

/// # Safety
/// Input follows ox_content_parse.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ox_content_transform(data: *const u8, len: usize, flags: u32) -> OxBuffer {
    checked(|| {
        options(flags).ok_or(INVALID)?;
        // SAFETY: borrowed only while transforming.
        let text = unsafe { input(data, len) }.ok_or(INVALID)?;
        let result = MarkdownTransformer::from_options(&TransformOptions {
            gfm: Some(flags & GFM != 0),
            toc_max_depth: Some(6),
            sanitize: (flags & RAW == 0)
                .then(|| SanitizeOptions { enabled: Some(true), ..Default::default() }),
            ..Default::default()
        })
        .transform(text);
        let metadata: Value = serde_json::from_str(&result.frontmatter).map_err(|_| PARSE_ERROR)?;
        Ok(json!({"html":result.html,"frontmatter":metadata,"toc":toc(&result.toc),"errors":result.errors}).to_string())
    })
}

/// # Safety
/// Input follows ox_content_parse.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ox_content_prepare(data: *const u8, len: usize) -> OxBuffer {
    checked(|| {
        // SAFETY: borrowed only while extracting frontmatter.
        let (content, metadata) = parse_frontmatter(unsafe { input(data, len) }.ok_or(INVALID)?);
        Ok(json!({"content":content,"frontmatter":metadata}).to_string())
    })
}
