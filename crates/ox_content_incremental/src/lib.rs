//! Incremental Markdown parsing and rendering for streaming UI.
//!
//! This crate keeps the one-shot parser and renderer fast paths untouched. It
//! supports append-only streams and UTF-8 range edits with HTML patches.

mod boundary;
mod editor;
mod parser;
mod provisional;
mod renderer;
mod result;

pub use boundary::stable_prefix_len;
pub use editor::{EditError, EditableMarkdown, HtmlPatch};
pub use parser::IncrementalParser;
pub use provisional::complete_provisional_markdown;
pub use renderer::IncrementalHtmlRenderer;
pub use result::{IncrementalParseResult, IncrementalRenderOptions, IncrementalRenderResult};
