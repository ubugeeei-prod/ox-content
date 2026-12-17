//! Full-text search engine for Ox Content.
//!
//! This crate provides a lightweight, high-performance full-text search engine
//! for Markdown documents processed by Ox Content.
//!
//! # Features
//!
//! - TF-IDF based scoring for relevance ranking
//! - Multi-field search (title, body, headings, code)
//! - Prefix matching for autocomplete
//! - Serializable index for build-time generation
//!
//! # Example
//!
//! ```ignore
//! use ox_content_search::{SearchIndex, SearchIndexBuilder, SearchOptions};
//!
//! // Build index at build time
//! let mut builder = SearchIndexBuilder::new();
//! builder.add_document("getting-started", "Getting Started", "Welcome to the docs...");
//! let index = builder.build();
//!
//! // Serialize for client-side use
//! let json = index.to_json();
//!
//! // Search at runtime
//! let results = index.search("getting started", &SearchOptions::default());
//! ```

mod files;
mod fuzzy;
mod index;
mod indexer;
mod markdown;
mod packed;
mod query;
mod runtime;
mod scope;
mod tokenizer;

pub use files::{collect_markdown_files, strip_markdown_extension, write_search_index};
pub use index::{Field, Posting, SearchDocument, SearchIndex, SearchIndexBuilder};
pub use indexer::DocumentIndexer;
pub use markdown::{
    SearchIndexBuildOptions, build_directory_index, build_search_index_from_directory,
    build_search_index_from_directory_with_options, build_search_index_json,
    extract_search_document_from_source,
    extract_search_document_from_source_with_transform_options, search_document_id,
    search_document_url,
};
pub use query::{SearchOptions, SearchResult, SearchResultMetadata, SearchResultRanking};
pub use runtime::{
    SearchRuntimeOptions, generate_search_module, generate_search_module_with_options,
};
pub use scope::{
    ScopedSearchQuery, SearchQuery, SearchQueryFilter, get_search_document_scopes,
    matches_search_scopes, parse_scoped_search_query, parse_search_query,
};
