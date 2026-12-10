use super::head::HeadDiagnostic;
use super::nav_cache::{Sidebar, SidebarCache};
use super::page::{NavGroup, PageData, SsgConfig};
use super::render_inner::generate_html_inner;

/// Themed HTML plus page-head diagnostics.
pub struct GeneratedHtml {
    pub html: String,
    pub diagnostics: Vec<HeadDiagnostic>,
}

/// Generates a complete HTML page for SSG.
///
/// This function creates a full HTML document with navigation sidebar,
/// content area, table of contents, search functionality, and theme toggle.
pub fn generate_html(page_data: &PageData, nav_groups: &[NavGroup], config: &SsgConfig) -> String {
    generate_html_result(page_data, nav_groups, config).html
}

/// Same as [`generate_html`], with head-validation findings.
pub fn generate_html_result(
    page_data: &PageData,
    nav_groups: &[NavGroup],
    config: &SsgConfig,
) -> GeneratedHtml {
    generate_html_result_with_auto_navigation(page_data, nav_groups, config, false)
}

/// Generates themed HTML and scopes large inferred sidebars when requested.
pub fn generate_html_result_with_auto_navigation(
    page_data: &PageData,
    nav_groups: &[NavGroup],
    config: &SsgConfig,
    auto_navigation: bool,
) -> GeneratedHtml {
    let sidebar = Sidebar::Direct { nav_groups, auto_navigation };
    let generated = generate_html_inner(page_data, &sidebar, config);
    GeneratedHtml { html: generated.html, diagnostics: generated.head.diagnostics }
}

/// Same as [`generate_html_result_with_auto_navigation`] for one page of a
/// batch: every page given the same `sidebar` shares its rendered navigation.
pub fn generate_html_result_with_sidebar(
    page_data: &PageData,
    sidebar: &SidebarCache<'_>,
    config: &SsgConfig,
) -> GeneratedHtml {
    let generated = generate_html_inner(page_data, &Sidebar::Cached(sidebar), config);
    GeneratedHtml { html: generated.html, diagnostics: generated.head.diagnostics }
}
