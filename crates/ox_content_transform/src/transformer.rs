mod component_script;
mod frontmatter;
mod island_loads;
mod options;
#[cfg(test)]
mod tests;
mod toc;

use ox_content_allocator::Allocator;
use ox_content_ast::Document;
use ox_content_mdast::{
    mdast_raw::{
        self, MDAST_SECTION_CONTENT, MDAST_SECTION_FRONTMATTER, MDAST_SECTION_SOURCE_ORIGIN,
    },
    transfer::{TransferBufferBuilder, TransferError, TransferPayloadKind},
};
use ox_content_parser::{ParseError, Parser, ParserOptions};
use ox_content_renderer::{HtmlRenderer, HtmlRendererOptions};

pub use frontmatter::{
    PreparedMarkdownSource, SourceOrigin, parse_frontmatter, parse_frontmatter_ordered,
    stringify_frontmatter, stringify_ordered_frontmatter,
};

use frontmatter::{parse_frontmatter_with_origin, source_without_frontmatter};
pub(crate) use options::transform_options_to_parser_options;
use options::transform_options_to_renderer_options;
pub(crate) use toc::extract_toc;

use crate::{
    SanitizeOptions, TransformOptions, TransformResult,
    features::{self, TransformFeatureOptions},
    mdx_metadata::{MdxMetadata, extract_mdx_metadata},
};

const PREPARED_SOURCE_PAYLOAD_VERSION: u32 = 1;
const PREPARED_SOURCE_SECTION_CONTENT: u32 = 1;
const PREPARED_SOURCE_SECTION_FRONTMATTER: u32 = 2;
const PREPARED_SOURCE_SECTION_SOURCE_ORIGIN: u32 = 3;

/// A parsed document on its way to a JavaScript `transformers` hook.
pub struct MdastTransform {
    /// The tree, as mdast JSON.
    pub ast_json: String,
    /// Frontmatter as JSON, which the tree has no room for.
    pub frontmatter: String,
    /// Preprocessing and parse errors collected so far.
    pub errors: Vec<String>,
}

pub struct MarkdownTransformer {
    frontmatter: bool,
    toc_max_depth: u8,
    parser_options: ParserOptions,
    renderer_options: HtmlRendererOptions,
    feature_options: TransformFeatureOptions,
    sanitize_options: Option<SanitizeOptions>,
}

impl MarkdownTransformer {
    pub fn with_frontmatter(frontmatter: bool) -> Self {
        Self {
            frontmatter,
            toc_max_depth: 3,
            parser_options: ParserOptions::default(),
            renderer_options: HtmlRendererOptions::new(),
            feature_options: TransformFeatureOptions::default(),
            sanitize_options: None,
        }
    }

    pub fn from_options(options: &TransformOptions) -> Self {
        Self {
            frontmatter: options.frontmatter.unwrap_or(true),
            toc_max_depth: options.toc_max_depth.unwrap_or(3),
            parser_options: transform_options_to_parser_options(options),
            renderer_options: transform_options_to_renderer_options(options),
            feature_options: TransformFeatureOptions::from_options(options),
            sanitize_options: options.sanitize.clone(),
        }
    }

    pub fn transform(&self, source: &str) -> TransformResult {
        let prepared = self.prepare_source(source);
        let preprocessed = features::preprocess_markdown_with_frontmatter(
            &prepared.content,
            &self.feature_options,
            &prepared.frontmatter,
        );
        let content = preprocessed.source.as_ref();
        // Preprocessors may return borrowed or owned content. Size the arena
        // from the exact slice that will be parsed, not the original source, so
        // generated feature content and stripped frontmatter both get an arena
        // that matches their actual AST footprint.
        let allocator = Allocator::for_source_len(content.len());
        let parse_result = self.parse_document(&allocator, content);
        let mut errors = prepared.errors.clone();
        errors.extend(preprocessed.errors);

        match parse_result {
            Ok(document) => self.finish(
                &document,
                serde_json::to_string(&prepared.frontmatter).unwrap_or_else(|_| "{}".to_string()),
                errors,
                // Only an MDX parse produces the nodes the metadata comes from.
                self.parser_options.mdx,
            ),
            Err(error) => TransformResult {
                html: String::new(),
                frontmatter: "{}".to_string(),
                toc: vec![],
                errors: {
                    errors.push(error.to_string());
                    errors
                },
                imports: vec![],
                exports: vec![],
                components: vec![],
            },
        }
    }

    /// Runs a transform up to the point where the tree exists.
    ///
    /// The counterpart to [`Self::transform_from_mdast_json`]: frontmatter is
    /// parsed and the opt-in Markdown features are expanded, then the tree is
    /// handed over as JSON for a `transformers` hook to rewrite.
    pub fn transform_mdast_json(&self, source: &str) -> MdastTransform {
        let prepared = self.prepare_source(source);
        let preprocessed = features::preprocess_markdown_with_frontmatter(
            &prepared.content,
            &self.feature_options,
            &prepared.frontmatter,
        );
        let content = preprocessed.source.as_ref();
        let allocator = Allocator::for_source_len(content.len());
        let frontmatter =
            serde_json::to_string(&prepared.frontmatter).unwrap_or_else(|_| "{}".to_string());
        let mut errors = prepared.errors.clone();
        errors.extend(preprocessed.errors);

        match self.parse_document(&allocator, content) {
            Ok(document) => MdastTransform {
                ast_json: ox_content_mdast::mdast::to_mdast_json(&document),
                frontmatter,
                errors,
            },
            Err(error) => {
                errors.push(error.to_string());
                MdastTransform { ast_json: String::new(), frontmatter, errors }
            }
        }
    }

    /// Finishes a transform from an mdast the caller may have rewritten.
    ///
    /// [`Self::transform`] owns the whole pipeline. This is the half after
    /// parsing, so a `transformers` hook running in JavaScript can rewrite
    /// the tree between the two without losing HTML postprocessing,
    /// sanitization, the table of contents, or the MDX metadata.
    ///
    /// `frontmatter_json` is carried through untouched: it was parsed on the
    /// way out and the tree has no room for it.
    pub fn transform_from_mdast_json(
        &self,
        mdast_json: &str,
        frontmatter_json: &str,
    ) -> TransformResult {
        let allocator = Allocator::for_source_len(mdast_json.len());
        let document = match ox_content_mdast::from_json::from_mdast_json(&allocator, mdast_json) {
            Ok(document) => document,
            Err(error) => {
                return TransformResult {
                    html: String::new(),
                    frontmatter: frontmatter_json.to_string(),
                    toc: vec![],
                    errors: vec![error.to_string()],
                    imports: vec![],
                    exports: vec![],
                    components: vec![],
                };
            }
        };

        // A hook may hand back MDX nodes whatever the parser options say.
        self.finish(&document, frontmatter_json.to_string(), Vec::new(), true)
    }

    pub fn transform_mdast_raw(&self, source: &str) -> ox_content_mdast::transfer::Result<Vec<u8>> {
        let prepared = self.prepare_source(source);
        let preprocessed = features::preprocess_markdown_with_frontmatter(
            &prepared.content,
            &self.feature_options,
            &prepared.frontmatter,
        );
        let content = preprocessed.source.as_ref();
        let content_bytes = content.as_bytes().to_vec();
        let frontmatter_bytes = serde_json::to_vec(&prepared.frontmatter)
            .map_err(|error| TransferError::new(error.to_string()))?;
        let allocator = Allocator::for_source_len(content.len());
        let document = self
            .parse_document(&allocator, content)
            .map_err(|error| TransferError::new(error.to_string()))?;

        mdast_raw::to_mdast_raw_with_sections(
            &document,
            vec![
                (MDAST_SECTION_CONTENT, content_bytes),
                (MDAST_SECTION_FRONTMATTER, frontmatter_bytes),
                (MDAST_SECTION_SOURCE_ORIGIN, prepared.source_origin.to_bytes()),
            ],
        )
    }

    pub fn prepare_source_raw(&self, source: &str) -> ox_content_mdast::transfer::Result<Vec<u8>> {
        let prepared = self.prepare_source(source);
        let frontmatter_bytes = serde_json::to_vec(&prepared.frontmatter)
            .map_err(|error| TransferError::new(error.to_string()))?;
        let mut builder = TransferBufferBuilder::new(
            TransferPayloadKind::PreparedSource,
            PREPARED_SOURCE_PAYLOAD_VERSION,
            0,
        );
        builder.push_section(PREPARED_SOURCE_SECTION_CONTENT, prepared.content.into_bytes());
        builder.push_section(PREPARED_SOURCE_SECTION_FRONTMATTER, frontmatter_bytes);
        builder
            .push_section(PREPARED_SOURCE_SECTION_SOURCE_ORIGIN, prepared.source_origin.to_bytes());
        builder.finish()
    }

    /// Renders a parsed document and everything that follows rendering.
    fn finish(
        &self,
        document: &Document<'_>,
        frontmatter: String,
        mut errors: Vec<String>,
        may_hold_mdx: bool,
    ) -> TransformResult {
        // Imports, exports and components are read from MDX nodes alone, so
        // a document that cannot hold one is not walked for them.
        let metadata =
            if may_hold_mdx { extract_mdx_metadata(document) } else { MdxMetadata::default() };
        let mut renderer = HtmlRenderer::with_options(self.renderer_options.clone());
        renderer.set_island_loads(island_loads::island_loads(&metadata.imports, &mut errors));
        let mut html = renderer.render(document);
        if self.feature_options.has_postprocess() {
            let postprocessed = features::postprocess_html(&html, &self.feature_options);
            html = postprocessed.html;
            errors.extend(postprocessed.errors);
        }
        if self.sanitize_options.is_some() {
            html = crate::sanitize::sanitize_html(&html, self.sanitize_options.as_ref());
        }

        TransformResult {
            html,
            frontmatter,
            toc: extract_toc(
                document,
                self.toc_max_depth,
                self.renderer_options.semantic_footnotes,
            ),
            errors,
            imports: metadata.imports,
            exports: metadata.exports,
            components: metadata.components,
        }
    }

    pub fn parse_document<'a>(
        &self,
        allocator: &'a Allocator,
        source: &'a str,
    ) -> Result<Document<'a>, ParseError> {
        Parser::with_options(allocator, source, self.parser_options.clone()).parse()
    }

    pub fn render_html(&self, document: &Document<'_>) -> String {
        let mut renderer = HtmlRenderer::with_options(self.renderer_options.clone());
        renderer.render(document)
    }

    pub fn prepare_source(&self, source: &str) -> PreparedMarkdownSource {
        // With MDX on, a leading component `<script>` may come before the
        // frontmatter. Swap the two so the ordinary split applies; the body
        // after them keeps its offsets.
        let hoisted = (self.parser_options.mdx && self.frontmatter)
            .then(|| component_script::hoist_frontmatter(source))
            .flatten();
        let source = hoisted.as_deref().unwrap_or(source);

        let mut prepared = if self.frontmatter {
            parse_frontmatter_with_origin(source)
        } else {
            // Frontmatter-disabled mode keeps a simple owned copy because this
            // value may cross NAPI as a prepared-source payload; the parse hot
            // path borrows from this string rather than reparsing YAML.
            source_without_frontmatter(source)
        };
        if self.parser_options.mdx {
            component_script::blank_component_script(&mut prepared.content, &mut prepared.errors);
        }
        prepared
    }
}
