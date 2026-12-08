//! Inline-level HTML visitor helpers.
//!
//! Inline nodes primarily write escaped text or small tags. This module also owns link
//! and image URL sanitization so URL escaping and Markdown link conversion happen in a
//! single place.

use ox_content_ast::{
    Break, Delete, Emphasis, Image, InlineCode, InlineMath, Link, Strong, Subscript, Superscript,
    Text,
};

use super::HtmlRenderer;

impl HtmlRenderer {
    #[inline(never)]
    pub(in crate::html::renderer) fn render_text(&mut self, text: &Text<'_>) {
        crate::profile_span_detail!("renderer::visit_text");
        // See the matching gate in `visit_inline_node`: the cached
        // `autolink_index` already encodes `autolink_urls && !patterns.is_empty()`.
        if self.autolink_index.is_some() && !self.in_link {
            self.write_text_with_autolinks(text.value);
        } else {
            self.write_escaped(text.value);
        }
    }

    #[inline(never)]
    pub(in crate::html::renderer) fn render_emphasis(&mut self, emphasis: &Emphasis<'_>) {
        crate::profile_span_detail!("renderer::visit_emphasis");
        self.write("<em>");
        for child in &emphasis.children {
            self.visit_inline_node(child);
        }
        self.write("</em>");
    }

    #[inline(never)]
    pub(in crate::html::renderer) fn render_strong(&mut self, strong: &Strong<'_>) {
        crate::profile_span_detail!("renderer::visit_strong");
        self.write("<strong>");
        for child in &strong.children {
            self.visit_inline_node(child);
        }
        self.write("</strong>");
    }

    #[inline(never)]
    pub(in crate::html::renderer) fn render_inline_code(&mut self, inline_code: &InlineCode<'_>) {
        crate::profile_span_detail!("renderer::visit_inline_code");
        self.write("<code>");
        self.write_escaped(inline_code.value);
        self.write("</code>");
    }

    #[inline(never)]
    pub(in crate::html::renderer) fn render_inline_math(&mut self, inline_math: &InlineMath<'_>) {
        crate::profile_span_detail!("renderer::visit_inline_math");
        self.write("<span class=\"ox-math ox-math-inline\" data-ox-tex=\"");
        self.write_attribute_escaped(inline_math.value);
        self.write("\"><math><mtext>");
        self.write_escaped(inline_math.value);
        self.write("</mtext></math></span>");
    }

    #[inline(never)]
    pub(in crate::html::renderer) fn render_break(&mut self, _break_node: &Break) {
        crate::profile_span_detail!("renderer::visit_break");
        self.output.push_str(self.options.hard_break());
    }

    #[inline(never)]
    pub(in crate::html::renderer) fn render_link(&mut self, link: &Link<'_>) {
        crate::profile_span!("renderer::visit_link");
        self.write("<a href=\"");
        let converted_url =
            if self.options.convert_md_links { self.convert_markdown_url(link.url) } else { None };
        let href = self.sanitized_url(converted_url.as_deref().unwrap_or(link.url), "#");
        self.write_url_escaped(href);
        self.write("\"");
        // Add target="_blank" for external links (http:// or https://)
        if self.options.link_target_blank
            && (href.starts_with("http://") || href.starts_with("https://"))
        {
            self.write(" target=\"_blank\" rel=\"noopener noreferrer\"");
        }
        if let Some(title) = link.title {
            self.write(" title=\"");
            self.write_escaped(title);
            self.write("\"");
        }
        self.write(">");
        // Suppress URL auto-linking inside the anchor — children text nodes
        // may contain literal URLs that we must not wrap in a nested <a>.
        let prev_in_link = self.in_link;
        self.in_link = true;
        for child in &link.children {
            self.visit_inline_node(child);
        }
        self.in_link = prev_in_link;
        self.write("</a>");
    }

    #[inline(never)]
    pub(in crate::html::renderer) fn render_image(&mut self, image: &Image<'_>) {
        crate::profile_span_detail!("renderer::visit_image");
        self.write("<img src=\"");
        let converted_url =
            if self.options.convert_md_links { self.convert_markdown_url(image.url) } else { None };
        let src = self.sanitized_url(converted_url.as_deref().unwrap_or(image.url), "");
        self.write_url_escaped(src);
        self.write("\" alt=\"");
        self.write_escaped(image.alt);
        self.write("\"");
        if let Some(title) = image.title {
            self.write(" title=\"");
            self.write_escaped(title);
            self.write("\"");
        }
        if self.options.xhtml {
            self.write(" />");
        } else {
            self.write(">");
        }
    }

    #[inline(never)]
    pub(in crate::html::renderer) fn render_delete(&mut self, delete: &Delete<'_>) {
        crate::profile_span_detail!("renderer::visit_delete");
        self.write("<del>");
        for child in &delete.children {
            self.visit_inline_node(child);
        }
        self.write("</del>");
    }

    #[inline(never)]
    pub(in crate::html::renderer) fn render_superscript(&mut self, superscript: &Superscript<'_>) {
        crate::profile_span_detail!("renderer::visit_superscript");
        self.write("<sup>");
        for child in &superscript.children {
            self.visit_inline_node(child);
        }
        self.write("</sup>");
    }

    #[inline(never)]
    pub(in crate::html::renderer) fn render_subscript(&mut self, subscript: &Subscript<'_>) {
        crate::profile_span_detail!("renderer::visit_subscript");
        self.write("<sub>");
        for child in &subscript.children {
            self.visit_inline_node(child);
        }
        self.write("</sub>");
    }
}
