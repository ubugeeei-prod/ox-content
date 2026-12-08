//! Stateful HTML renderer and public render entry point.
//!
//! The renderer struct lives here, while specialized child modules implement output
//! helpers, block and inline visitors, URL rewriting, callouts, and code block details.
//! This keeps the public constructor/render path visible without forcing unrelated
//! rendering rules into one large file.

mod blocks;
mod callout;
mod code_block;
mod definition_list;
mod footnotes;
mod hooks;
mod incremental;
mod inlines;
mod links;
mod mdx;
mod table;
mod visit;
mod write;

use compact_str::CompactString;
use ox_content_ast::{Document, Node};
use rustc_hash::FxHashMap;

use super::autolink::FirstByteIndex;
use super::escape::{write_escaped_into, write_url_escaped_into};
use super::options::{HtmlRendererOptions, RendererOptions};
use super::toc::{InlineTocEntry, collect_inline_toc_entries, scan_document_for_render};
use crate::render::{RenderResult, Renderer};

pub use hooks::{HtmlRenderContext, HtmlRenderControl, HtmlRenderHooks, NoHtmlRenderHooks};
pub use mdx::IslandLoad;

// Most pages have fewer than 64 distinct heading IDs. Reserving for every
// heading wastes space when a long document repeats the same heading text;
// the map can still grow when the IDs really are distinct.
const INITIAL_HEADING_ID_RESERVE_LIMIT: usize = 64;

/// Stateful HTML renderer for Markdown AST documents.
///
/// A renderer instance owns reusable buffers for heading IDs, inline table-of-contents
/// entries, and autolink scanning. Reusing the same instance across renders avoids a
/// set of hot-path allocations while keeping the public API as simple as
/// [`HtmlRenderer::render`].
pub struct HtmlRenderer {
    options: RendererOptions,
    output: String,
    /// Keyed by `CompactString` rather than `String`: heading slugs are
    /// short (median 22 bytes on the bundled corpora), so the majority sit
    /// inside `CompactString`'s 24-byte inline capacity and cost no heap
    /// allocation at all. This map is the renderer's single largest
    /// allocation source — one insert per unique heading.
    heading_id_counts: FxHashMap<CompactString, usize>,
    /// How many times each footnote identifier has been referenced so
    /// far in this render, so repeated references can be given unique
    /// `fnref-` ids. Cleared per `render()` like the heading id map.
    footnote_ref_counts: FxHashMap<String, usize>,
    /// Source identifier → list index for semantic footnotes. One insert
    /// per unique footnote; later markers look up this map.
    footnote_index: FxHashMap<CompactString, u32>,
    /// Document-order footnote list used when `semantic_footnotes` is on.
    footnote_records: Vec<footnotes::FootnoteRecord>,
    /// Slugs already handed to a footnote, mapped to the next `-N` suffix
    /// to try for that slug as a base. Presence means "taken", so one
    /// lookup answers both questions the uniquifier asks. This replaces a
    /// scan of `footnote_records` per footnote, which made a document of
    /// many footnotes quadratic. Cleared per render like the heading map.
    footnote_slug_counts: FxHashMap<CompactString, usize>,
    toc_entries: Vec<InlineTocEntry>,
    /// Whether the document being rendered contains at least one
    /// `[[toc]]` directive paragraph. Cached at `render()` entry so each
    /// `visit_paragraph` can skip the marker check entirely when no
    /// directive exists (the common case). Kept separate from
    /// `toc_entries.is_empty()` because a document may have a marker
    /// AND zero entries (no headings, or all filtered by `toc_max_depth`)
    /// — in that case we still need to suppress the literal `[[toc]]`
    /// text from the output.
    document_has_toc_marker: bool,
    /// Reusable scratch buffer for the raw concatenated heading text in
    /// `heading_id`. A long-lived buffer avoids paying for a fresh
    /// `String` allocation per heading — `slugify_heading` previously
    /// allocated one `text` String per call.
    heading_text_scratch: String,
    /// Reusable scratch buffer for the slugified id. The final id that
    /// ends up in `heading_id_counts` is copied out of here on vacant
    /// inserts; the buffer itself stays around across renders.
    heading_slug_scratch: String,
    /// Unique heading id for the heading currently being written, including
    /// any `-N` suffix. Permalinks reuse this exact value instead of
    /// slugifying again.
    heading_id_scratch: String,
    /// 1-based code block index inside the current render. Code-line link
    /// metadata uses this only when a block has no filename/title to derive a
    /// human-readable fragment prefix from.
    code_block_index: usize,
    /// Suppresses URL auto-linking while we're already inside an `<a>` so
    /// the builtin can't nest anchors. Tracked manually rather than via
    /// the AST because `visit_text` can be reached through many parents
    /// (paragraphs, headings, emphasis, …) and only the link case needs
    /// to mask it out.
    in_link: bool,
    /// Named MDX island children run the GFM tagfilter on raw HTML so a
    /// `<script>` in component children cannot execute. Cleared while the
    /// island writes its own non-executing JSON payload.
    in_mdx_island_children: bool,
    /// First-byte skip index for the autolink scanner. It depends only on
    /// immutable options, so it is initialized once with the renderer and
    /// reused across renders. `None` when autolinking is disabled.
    autolink_index: Option<FirstByteIndex>,
    /// Hydration timing per component binding, from the document's imports
    /// (`with { island: "visible" }`). Empty unless the caller sets it.
    island_loads: FxHashMap<String, IslandLoad>,
}

impl HtmlRenderer {
    /// Creates a new HTML renderer with default options.
    #[must_use]
    pub fn new() -> Self {
        Self::with_renderer_options(RendererOptions::defaults())
    }

    /// Creates a new HTML renderer with the specified options.
    #[must_use]
    pub fn with_options(options: HtmlRendererOptions) -> Self {
        Self::with_renderer_options(options.into())
    }

    fn with_renderer_options(options: RendererOptions) -> Self {
        let autolink_patterns = options.autolink_patterns();
        let autolink_index = if options.autolink_urls && !autolink_patterns.is_empty() {
            Some(FirstByteIndex::from_patterns(autolink_patterns))
        } else {
            None
        };
        Self {
            options,
            output: String::new(),
            heading_id_counts: FxHashMap::default(),
            footnote_ref_counts: FxHashMap::default(),
            footnote_index: FxHashMap::default(),
            footnote_records: Vec::new(),
            footnote_slug_counts: FxHashMap::default(),
            toc_entries: Vec::new(),
            document_has_toc_marker: false,
            // Most headings are a single text node and can borrow that text
            // directly. Allocate a collection buffer only for mixed content.
            heading_text_scratch: String::new(),
            // The slug and ID buffers are used for every generated heading.
            heading_slug_scratch: String::with_capacity(64),
            heading_id_scratch: String::with_capacity(64),
            code_block_index: 0,
            in_link: false,
            in_mdx_island_children: false,
            autolink_index,
            island_loads: FxHashMap::default(),
        }
    }

    /// Sets when each imported component hydrates, keyed by its local binding
    /// (the part before the first `.` for member names such as `Icons.Star`).
    /// Islands whose binding is not in the map keep the runtime default.
    pub fn set_island_loads(&mut self, loads: FxHashMap<String, IslandLoad>) {
        self.island_loads = loads;
    }

    /// Renders a document to HTML string.
    #[must_use]
    pub fn render(&mut self, document: &Document<'_>) -> String {
        self.render_into_output(document);
        std::mem::take(&mut self.output)
    }

    /// Renders a document and returns a borrow of the renderer's own output
    /// buffer instead of handing the buffer away.
    ///
    /// [`Self::render`] moves the buffer out, so a reused renderer starts the
    /// next document from zero capacity and pays for the growth again. Callers
    /// that copy the HTML somewhere else anyway (the NAPI boundary copies it
    /// into a JavaScript string) should prefer this: the buffer stays warm and
    /// steady-state rendering stops allocating for output entirely. The borrow
    /// lasts until the next render call.
    #[must_use]
    pub fn render_borrowed(&mut self, document: &Document<'_>) -> &str {
        self.render_into_output(document);
        &self.output
    }

    fn render_into_output(&mut self, document: &Document<'_>) {
        crate::profile_span!("renderer::render");
        self.prepare_render(document);
        self.render_document(document);
        self.finish_render();
    }

    pub(in crate::html::renderer) fn prepare_render(&mut self, document: &Document<'_>) {
        self.output.clear();
        self.in_mdx_island_children = false;
        // Renderer setup is intentionally split into a cheap structural scan
        // and the expensive optional work. TOC collection walks every heading
        // and allocates a slug per entry, which used to fire on every render
        // regardless of whether a `[[toc]]` directive existed. The scan below
        // records only booleans/counts, so documents without TOC markers skip
        // all TOC allocation while the heading count still lets us reserve the
        // unique-id map once.
        self.toc_entries.clear();
        self.code_block_index = 0;
        let document_scan = scan_document_for_render(document);
        self.document_has_toc_marker = document_scan.has_toc_marker;
        if self.document_has_toc_marker {
            collect_inline_toc_entries(document, self.options.toc_max_depth, &mut self.toc_entries);
        }
        self.heading_id_counts.clear();
        self.heading_id_counts
            .reserve(document_scan.heading_count.min(INITIAL_HEADING_ID_RESERVE_LIMIT));
        self.clear_footnote_state();
        // HTML output is typically 2×–3× the markdown source (every
        // `**bold**` becomes `<strong>...</strong>` etc.) so the prior
        // 1.5× estimate kept undersizing the buffer and forcing 1–2
        // power-of-two reallocs per render on docs >32 KB. 2× hits the
        // realistic mean for the bundled corpora (rust-book / vite /
        // vue / typescript-handbook all land between 1.8× and 2.6×).
        let estimated_len = (document.span.len() as usize).saturating_mul(2);
        if self.output.capacity() < estimated_len {
            self.output.reserve(estimated_len - self.output.capacity());
        }
    }

    pub(in crate::html::renderer) fn finish_render(&mut self) {
        self.finish_semantic_footnotes();
    }

    pub(in crate::html::renderer) fn render_document(&mut self, document: &Document<'_>) {
        for child in &document.children {
            self.render_node(child);
        }
    }

    #[inline]
    pub(in crate::html::renderer) fn render_node(&mut self, node: &Node<'_>) {
        crate::profile_span_detail!("renderer::render_node");
        match node {
            Node::Paragraph(node) => self.render_paragraph(node),
            Node::Heading(node) => self.render_heading(node),
            Node::ThematicBreak(node) => self.render_thematic_break(node),
            Node::BlockQuote(node) => self.render_block_quote(node),
            Node::List(node) => self.render_list(node),
            Node::ListItem(node) => self.render_list_item(node),
            Node::CodeBlock(node) => self.render_code_block(node),
            Node::MathBlock(node) => self.render_math_block(node),
            Node::Html(node) => self.render_html(node),
            Node::Table(node) => self.render_table(node),
            Node::DefinitionList(node) => self.render_definition_list(node),
            Node::DefinitionListTerm(node) => self.render_definition_list_term(node),
            Node::DefinitionListDefinition(node) => self.render_definition_list_definition(node),
            Node::Text(node) => self.render_text(node),
            Node::Emphasis(node) => self.render_emphasis(node),
            Node::Strong(node) => self.render_strong(node),
            Node::InlineCode(node) => self.render_inline_code(node),
            Node::InlineMath(node) => self.render_inline_math(node),
            Node::Break(node) => self.render_break(node),
            Node::Link(node) => self.render_link(node),
            Node::Image(node) => self.render_image(node),
            Node::Delete(node) => self.render_delete(node),
            Node::Superscript(node) => self.render_superscript(node),
            Node::Subscript(node) => self.render_subscript(node),
            Node::FootnoteReference(node) => self.render_footnote_reference(node),
            Node::Definition(_) => {}
            Node::FootnoteDefinition(node) => self.render_footnote_definition(node),
            Node::MdxJsxFlowElement(node) => self.render_mdx_jsx_flow_element(node),
            Node::MdxJsxTextElement(node) => self.render_mdx_jsx_text_element(node),
            Node::MdxjsEsm(_) | Node::MdxFlowExpression(_) | Node::MdxTextExpression(_) => {}
        }
    }

    pub(in crate::html::renderer) fn render_inline_toc(&mut self) {
        use std::fmt::Write as _;

        crate::profile_span!("renderer::render_inline_toc");

        if self.toc_entries.is_empty() {
            return;
        }

        self.write("<nav class=\"ox-toc\" aria-label=\"Table of contents\">\n<ul>\n");
        for entry in &self.toc_entries {
            self.output.push_str("<li class=\"ox-toc__item ox-toc__item--depth-");
            let _ = write!(self.output, "{}", entry.depth);
            self.output.push_str("\"><a href=\"#");
            write_url_escaped_into(&mut self.output, &entry.id);
            self.output.push_str("\">");
            write_escaped_into(&mut self.output, &entry.text);
            self.output.push_str("</a></li>\n");
        }
        self.write("</ul>\n</nav>\n");
    }
}

impl Default for HtmlRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl Renderer for HtmlRenderer {
    type Output = String;

    fn render(&mut self, document: &Document<'_>) -> RenderResult<Self::Output> {
        Ok(self.render(document))
    }
}
