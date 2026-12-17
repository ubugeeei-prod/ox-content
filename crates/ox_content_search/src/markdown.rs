use std::{fs, path::Path};

use ox_content_allocator::Allocator;
use ox_content_parser::{Parser, ParserOptions};
use ox_content_transform::features::{
    TransformFeatureOptions, preprocess_markdown_with_frontmatter,
};
use ox_content_transform::transformer::parse_frontmatter;
use ox_content_transform::{
    ConditionalBlockOptions, PublishStateOptions, TransformOptions, classify_publish_state,
};
use rayon::prelude::*;

use crate::{DocumentIndexer, SearchDocument, SearchIndexBuilder};

/// Optional filters applied while walking a content directory.
#[derive(Clone, Debug, Default)]
pub struct SearchIndexBuildOptions {
    /// When set, draft / unlisted / scheduled pages follow publish-state rules.
    pub publish_state: Option<PublishStateOptions>,
    /// Explicit MDX parser override. When omitted, `.mdx` files enable MDX.
    pub mdx: Option<bool>,
    /// Conditional blocks are resolved before extracting searchable content.
    pub conditional_blocks: Option<ConditionalBlockOptions>,
    /// Page file extension of the generated site (for example `.html`).
    ///
    /// When set, document URLs point at the emitted page files the same way
    /// SSG navigation hrefs do (`guide/index.html`), so static hosts without
    /// extensionless fallbacks can serve them. When omitted, URLs are the
    /// document id appended to `base`.
    pub page_extension: Option<String>,
}

pub fn extract_search_document_from_source(
    source: &str,
    id: String,
    url: String,
    parser_options: ParserOptions,
) -> SearchDocument {
    extract_search_document_from_source_with_transform_options(
        source,
        id,
        url,
        parser_options,
        None,
    )
}

pub fn extract_search_document_from_source_with_transform_options(
    source: &str,
    id: String,
    url: String,
    parser_options: ParserOptions,
    transform_options: Option<&TransformOptions>,
) -> SearchDocument {
    let (mut content, frontmatter) = parse_frontmatter(source);
    if let Some(transform_options) = transform_options {
        let feature_options = TransformFeatureOptions::from_options(transform_options);
        let preprocessed =
            preprocess_markdown_with_frontmatter(&content, &feature_options, &frontmatter);
        content = preprocessed.source.into_owned();
    }
    let frontmatter_title = frontmatter.get("title").and_then(|v| v.as_str()).map(String::from);
    let allocator = Allocator::for_source_len(content.len());
    let parser = Parser::with_options(&allocator, &content, parser_options);

    let result = parser.parse();
    let document = match &result {
        Ok(doc) => {
            let mut indexer = DocumentIndexer::new();
            indexer.extract(doc);

            let mut document = indexer.into_search_document(id, url);
            if let Some(title) = frontmatter_title {
                document.title = title;
            }
            document
        }
        Err(_) => SearchDocument {
            id,
            title: frontmatter_title.unwrap_or_default(),
            url,
            body: String::new(),
            headings: Vec::new(),
            code: Vec::new(),
        },
    };
    drop(result);

    document
}

pub fn build_search_index_json(documents: impl IntoIterator<Item = SearchDocument>) -> String {
    let mut builder = SearchIndexBuilder::new();

    for doc in documents {
        builder.add_document(doc);
    }

    builder.build().to_json()
}

pub fn search_document_id(src_dir: &Path, file: &str, extensions: &[String]) -> String {
    let file_path = Path::new(file);
    let relative_path = file_path.strip_prefix(src_dir).unwrap_or(file_path);
    let relative_path = relative_path.to_string_lossy().replace('\\', "/");

    crate::strip_markdown_extension(&relative_path, extensions)
}

/// Builds the public URL of a search document from its id.
///
/// Without `page_extension` the id is appended to `base` as is. With one, the
/// URL follows the SSG page layout: `index` maps to `{base}index{ext}`,
/// `guide/index` to `{base}guide/index{ext}`, and `guide` to
/// `{base}guide/index{ext}`.
pub fn search_document_url(base: &str, id: &str, page_extension: Option<&str>) -> String {
    let Some(extension) = page_extension else {
        return format!("{base}{id}");
    };
    if id == "index" || id.ends_with("/index") {
        format!("{base}{id}{extension}")
    } else {
        format!("{base}{id}/index{extension}")
    }
}

pub fn build_search_index_from_directory(
    src_dir: &str,
    base: &str,
    extensions: &[String],
) -> String {
    build_search_index_from_directory_with_options(src_dir, base, extensions, None)
}

/// Builds a search index, optionally honoring publish-state frontmatter.
pub fn build_search_index_from_directory_with_options(
    src_dir: &str,
    base: &str,
    extensions: &[String],
    options: Option<&SearchIndexBuildOptions>,
) -> String {
    build_directory_index(src_dir, base, extensions, options).to_json()
}

/// Build the native index before choosing a wire representation.
pub fn build_directory_index(
    src_dir: &str,
    base: &str,
    extensions: &[String],
    options: Option<&SearchIndexBuildOptions>,
) -> crate::SearchIndex {
    let src_path = Path::new(src_dir);
    let default_parser_options = ParserOptions::gfm();
    let publish_state = options.and_then(|opts| opts.publish_state.as_ref());
    let page_extension = options.and_then(|opts| opts.page_extension.as_deref());
    let transform_options = options.and_then(|opts| {
        opts.conditional_blocks.as_ref().map(|conditional_blocks| TransformOptions {
            conditional_blocks: Some(conditional_blocks.clone()),
            ..Default::default()
        })
    });
    // Reading and parsing each file is independent of every other file, and
    // it is most of the build: a large site re-parses thousands of pages
    // here. Rayon keeps the documents in file order, so the index is the same
    // as a sequential pass produces.
    let files = crate::collect_markdown_files(src_dir, extensions);
    let documents: Vec<SearchDocument> = files
        .par_iter()
        .filter_map(|file| {
            let source = fs::read_to_string(file).ok()?;
            if let Some(publish_state) = publish_state {
                let (_, frontmatter) = parse_frontmatter(&source);
                if !classify_publish_state(&frontmatter, publish_state).listed {
                    return None;
                }
            }
            let id = search_document_id(src_path, file, extensions);
            let url = search_document_url(base, &id, page_extension);

            let mut parser_options = default_parser_options.clone();
            parser_options.mdx = options.and_then(|opts| opts.mdx).unwrap_or_else(|| {
                Path::new(file)
                    .extension()
                    .and_then(|extension| extension.to_str())
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("mdx"))
            });

            Some(extract_search_document_from_source_with_transform_options(
                &source,
                id,
                url,
                parser_options,
                transform_options.as_ref(),
            ))
        })
        .collect();

    let mut builder = SearchIndexBuilder::new();
    for doc in documents {
        builder.add_document(doc);
    }
    builder.build()
}

#[cfg(test)]
mod tests;
