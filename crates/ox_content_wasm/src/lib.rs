//! WebAssembly bindings for Ox Content.
//!
//! This crate provides WASM bindings for using Ox Content in browsers
//! and other WebAssembly environments.

use rustc_hash::FxHashMap;
use serde::Serialize as _;

use wasm_bindgen::prelude::*;

use ox_content_parser::{Parser, ParserOptions};
use scratch::{RendererKey, with_scratch};

use frontmatter::parse_frontmatter;
pub use toc::TocEntry;
use toc::extract_toc;

mod frontmatter;
mod options;
mod scratch;
mod toc;

pub use options::WasmParserOptions;

/// Transform result containing HTML, frontmatter, and TOC.
#[derive(serde::Serialize)]
pub struct TransformResult {
    pub html: String,
    pub frontmatter: FxHashMap<String, serde_json::Value>,
    pub toc: Vec<TocEntry>,
    pub errors: Vec<String>,
}

// Per-instance keys avoid encoding the same field names for every heading.
thread_local! {
    static KEYS: [JsValue; 4] = ["html", "errors", "frontmatter", "toc"]
        .map(JsValue::from_str);
}

fn render_result(html: &str, error: Option<String>) -> JsValue {
    let out = js_sys::Object::new();
    let errors = js_sys::Array::new();
    if let Some(error) = error {
        errors.push(&JsValue::from_str(&error));
    }
    KEYS.with(|keys| {
        let _ = js_sys::Reflect::set(&out, &keys[0], &JsValue::from_str(html));
        let _ = js_sys::Reflect::set(&out, &keys[1], &errors);
    });
    out.into()
}

fn transform_result(
    html: &str,
    error: Option<String>,
    frontmatter: &FxHashMap<String, serde_json::Value>,
    toc: &[TocEntry],
) -> JsValue {
    let out = render_result(html, error);
    let metadata = if frontmatter.is_empty() {
        js_sys::Object::new().into()
    } else {
        let Ok(metadata) =
            frontmatter.serialize(&serde_wasm_bindgen::Serializer::json_compatible())
        else {
            return JsValue::NULL;
        };
        metadata
    };
    // Batch large TOCs into one JS string transfer instead of crossing the
    // boundary separately for every field of every heading.
    let entries = if toc.is_empty() {
        js_sys::Array::new().into()
    } else if toc.len() < 16 {
        toc.serialize(&serde_wasm_bindgen::Serializer::json_compatible()).unwrap_or(JsValue::NULL)
    } else {
        let Ok(json) = serde_json::to_string(toc) else {
            return JsValue::NULL;
        };
        js_sys::JSON::parse(&json).unwrap_or(JsValue::NULL)
    };
    KEYS.with(|keys| {
        let _ = js_sys::Reflect::set(&out, &keys[2], &metadata);
        let _ = js_sys::Reflect::set(&out, &keys[3], &entries);
    });
    out
}

/// Parses Markdown and renders to HTML.
#[wasm_bindgen(js_name = parseAndRender)]
pub fn parse_and_render(source: &str, options: Option<WasmParserOptions>) -> JsValue {
    render(source, options, |html| render_result(html, None))
        .unwrap_or_else(|error| render_result("", Some(error.to_string())))
}

/// Returns a JS string directly and throws on a parse error.
#[wasm_bindgen(js_name = renderHtml)]
pub fn render_html(
    source: &str,
    options: Option<WasmParserOptions>,
) -> Result<js_sys::JsString, JsError> {
    render(source, options, |html| js_sys::JsString::from(html)).map_err(Into::into)
}

fn render<T>(
    source: &str,
    options: Option<WasmParserOptions>,
    finish: impl FnOnce(&str) -> T,
) -> ox_content_parser::ParseResult<T> {
    let opts = options.unwrap_or_default();
    let parser_options = ParserOptions::from(&opts);
    let renderer_key = RendererKey {
        toc_max_depth: opts.toc_max_depth,
        autolink_urls: opts.autolink_urls,
        autolink_target_blank: opts.autolink_target_blank,
        link_target_blank: opts.link_target_blank,
        source_spans: opts.source_spans,
        autolink_patterns: opts.autolink_patterns,
        semantic_footnotes: opts.semantic_footnotes,
        heading_permalinks: opts.heading_permalinks,
        sanitize: opts.sanitize,
    };

    // The arena and renderer are reused across calls (see `scratch`); on a
    // small document the fresh-per-call versions of both used to dominate
    // the entire call.
    with_scratch(source.len(), &renderer_key, |allocator, renderer| {
        let doc = Parser::with_options(allocator, source, parser_options).parse()?;
        Ok(finish(renderer.render_borrowed(&doc)))
    })
}

/// Transforms Markdown source into HTML, frontmatter, and TOC.
#[wasm_bindgen]
pub fn transform(source: &str, options: Option<WasmParserOptions>) -> JsValue {
    let opts = options.unwrap_or_default();
    let toc_max_depth = opts.toc_max_depth;

    // Parse frontmatter into a borrowed content slice. In the common "no
    // frontmatter" case this avoids allocating a second Markdown string before
    // handing the source to the parser.
    let (content, frontmatter) = parse_frontmatter(source);

    // Parse markdown with the reused arena + renderer (see `scratch`).
    let parser_options = ParserOptions::from(&opts);
    let renderer_key = RendererKey {
        toc_max_depth,
        autolink_urls: opts.autolink_urls,
        autolink_target_blank: opts.autolink_target_blank,
        link_target_blank: opts.link_target_blank,
        source_spans: opts.source_spans,
        autolink_patterns: opts.autolink_patterns,
        semantic_footnotes: opts.semantic_footnotes,
        heading_permalinks: opts.heading_permalinks,
        sanitize: opts.sanitize,
    };

    with_scratch(content.len(), &renderer_key, |allocator, renderer| {
        match Parser::with_options(allocator, &content, parser_options).parse() {
            Ok(doc) => {
                let toc = extract_toc(&doc, toc_max_depth);
                transform_result(renderer.render_borrowed(&doc), None, &frontmatter, &toc)
            }
            Err(e) => transform_result("", Some(e.to_string()), &FxHashMap::default(), &[]),
        }
    })
}

/// Returns the version of ox_content_wasm.
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
