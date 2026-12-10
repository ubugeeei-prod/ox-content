use std::fmt::Write as _;

use super::utils::escape_html;
use super::{NavGroup, NavItem};

/// Restores the sidebar's collapse state and scroll position, then reveals the
/// current page's link if it is out of view.
///
/// The page template places it directly after the sidebar markup, so the first
/// frame and the cross-document view transition snapshot already show the
/// restored state; head stylesheets block it, so layout is final when it runs.
/// The deferred `ssg.js` only records later changes.
pub(super) const SIDEBAR_BOOTSTRAP_JS: &str = include_str!("sidebar_bootstrap.js");

/// Scopes the collapse-state keys to `base`, the same keys `ssg.js` writes.
///
/// The script is inline, so `base` goes in as an escaped string body: a quote
/// cannot end the literal and `</script>` cannot end the element.
pub(super) fn sidebar_bootstrap_js(base: &str) -> String {
    let quoted = serde_json::to_string(base).unwrap_or_default();
    let body = quoted.strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap_or_default();
    SIDEBAR_BOOTSTRAP_JS.replace("{{base}}", &body.replace('<', "\\u003c"))
}

#[cfg(test)]
pub(super) fn generate_nav_html(nav_groups: &[NavGroup], current_path: &str) -> String {
    generate_page_nav_html(nav_groups, current_path, false)
}

/// Sidebars with more entries than this are scoped to the active section when
/// the navigation was inferred from the file tree.
const LARGE_AUTO_NAV_THRESHOLD: usize = 512;

/// Large auto-generated sidebars are grouped by their top-level directory.
/// Rendering every group on every page makes a 2k-page site write hundreds of
/// megabytes of duplicate HTML. Above the threshold, keep the active section
/// server-rendered and reduce each sibling section to its representative link.
pub(super) fn generate_page_nav_html(
    nav_groups: &[NavGroup],
    current_path: &str,
    scope_large_auto_navigation: bool,
) -> String {
    let active_group = scoped_group(nav_groups, current_path, scope_large_auto_navigation);
    let mut html = String::new();
    render_rendition(&mut html, nav_groups, active_group, &mut Active::Page(current_path));
    html
}

/// The group a scoped sidebar keeps whole for `current_path`, or `None` when
/// every group is rendered in full.
pub(super) fn scoped_group(
    nav_groups: &[NavGroup],
    current_path: &str,
    scope_large_auto_navigation: bool,
) -> Option<usize> {
    if !scope_large_auto_navigation || !is_large(nav_groups) {
        return None;
    }
    nav_groups.iter().position(|group| group.items.iter().any(|item| item.path == current_path))
}

fn is_large(nav_groups: &[NavGroup]) -> bool {
    let item_count: usize = nav_groups.iter().map(|group| group.items.len()).sum();
    item_count > LARGE_AUTO_NAV_THRESHOLD
}

/// Renders every group, or with `active_group` set, that group in full and
/// each other group as its representative link.
pub(super) fn render_rendition(
    html: &mut String,
    nav_groups: &[NavGroup],
    active_group: Option<usize>,
    active: &mut Active<'_>,
) {
    let Some(active_group) = active_group else {
        render_nav_groups(html, nav_groups, active);
        return;
    };
    let scoped: Vec<_> = nav_groups
        .iter()
        .enumerate()
        .filter_map(|(index, group)| {
            if index == active_group {
                return Some(group.clone());
            }
            let item = representative_section_item(group)?.clone();
            Some(NavGroup {
                title: group.title.clone(),
                items: vec![item],
                collapsed: group.collapsed,
                sticky_collapsed: group.sticky_collapsed,
            })
        })
        .collect();
    render_nav_groups(html, &scoped, active);
}

/// Where the sidebar's ` active` class goes.
///
/// The current page is the only thing that differs between two pages'
/// sidebars, and it changes one class on one link. Rendering every link of a
/// large sidebar again for every page made a site's build quadratic in its
/// page count, so a batch renders each sidebar once, recording where the
/// class would go, and pages copy it.
pub(super) enum Active<'a> {
    /// Rendering for one page: links to it get the class.
    Page(&'a str),
    /// Rendering for every page: each link's insertion point is recorded.
    Record(&'a mut Vec<(String, usize)>),
}

impl Active<'_> {
    fn mark(&mut self, html: &mut String, item_path: &str) {
        // A sidebar group with no `link` of its own has an empty path, and so
        // does a page that is not part of the site's routes — the generated
        // `404.html` above all. Matching those two on equality lit up every
        // group header at once, so an entry without a route is never current.
        if item_path.is_empty() {
            return;
        }
        match self {
            Self::Page(current_path) => {
                if item_path == *current_path {
                    html.push_str(ACTIVE_CLASS);
                }
            }
            Self::Record(slots) => slots.push((item_path.to_string(), html.len())),
        }
    }
}

pub(super) const ACTIVE_CLASS: &str = " active";

fn representative_section_item(group: &NavGroup) -> Option<&NavItem> {
    let first = group.items.first()?;
    let prefix = first.path.split('/').next().unwrap_or_default();
    let index_path = format!("{prefix}/index");
    group.items.iter().find(|item| item.path == prefix || item.path == index_path).or(Some(first))
}

fn render_nav_groups(html: &mut String, nav_groups: &[NavGroup], active: &mut Active<'_>) {
    for (group_index, group) in nav_groups.iter().enumerate() {
        if group.collapsed.is_some() {
            let open = if group.collapsed == Some(true) { "" } else { " open" };
            // Tree-position keys survive translated labels and localized hrefs.
            let state_key = format!("group:{group_index}");
            let state_attr = nav_state_attr(group.sticky_collapsed, &state_key);
            push_fmt(
                html,
                format_args!(
                    "<details class=\"nav-section nav-section--collapsible\"{open}{state_attr}>\n  <summary class=\"nav-title nav-title--summary\">{}</summary>\n",
                    escape_html(&group.title)
                ),
            );
            render_nav_list(html, &group.items, active, false, &format!("group:{group_index}"));
            html.push_str("</details>\n");
        } else {
            push_fmt(
                html,
                format_args!(
                    "<div class=\"nav-section\">\n  <div class=\"nav-title\">{}</div>\n",
                    escape_html(&group.title)
                ),
            );
            render_nav_list(html, &group.items, active, false, &format!("group:{group_index}"));
            html.push_str("</div>\n");
        }
    }
}

fn render_nav_list(
    html: &mut String,
    items: &[NavItem],
    active: &mut Active<'_>,
    nested: bool,
    key_prefix: &str,
) {
    let class_name = if nested { "nav-list nav-list--nested" } else { "nav-list" };
    push_fmt(html, format_args!("  <ul class=\"{class_name}\">\n"));
    for (index, item) in items.iter().enumerate() {
        render_nav_item(html, item, active, &format!("{key_prefix}.{index}"));
    }
    html.push_str("  </ul>\n");
}

fn render_nav_item(html: &mut String, item: &NavItem, active: &mut Active<'_>, key_path: &str) {
    let href = safe_nav_href(&item.href);
    let title = escape_html(&item.title);
    if item.children.is_empty() {
        push_fmt(
            html,
            format_args!("    <li class=\"nav-item\"><a href=\"{href}\" class=\"nav-link"),
        );
        active.mark(html, &item.path);
        push_fmt(html, format_args!("\">{title}</a></li>\n"));
        return;
    }

    let open = if item.collapsed == Some(true) { "" } else { " open" };
    let state_key = format!("item:{key_path}");
    let state_attr = nav_state_attr(item.sticky_collapsed, &state_key);
    push_fmt(
        html,
        format_args!(
            "    <li class=\"nav-item nav-item--group\"><details class=\"nav-details\"{open}{state_attr}><summary class=\"nav-summary\"><a href=\"{href}\" class=\"nav-link nav-link--summary"
        ),
    );
    active.mark(html, &item.path);
    push_fmt(html, format_args!("\">{title}</a></summary>\n"));
    render_nav_list(html, &item.children, active, true, key_path);
    html.push_str("    </details></li>\n");
}

fn nav_state_attr(sticky_collapsed: Option<bool>, key: &str) -> String {
    if sticky_collapsed == Some(true) {
        format!(" data-ox-nav-state-key=\"{}\"", escape_html(key))
    } else {
        String::new()
    }
}

fn safe_nav_href(href: &str) -> String {
    let trimmed = href.trim();
    let lower = trimmed.to_ascii_lowercase();
    let safe_scheme = lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("mailto:");
    if trimmed.starts_with("//") || (trimmed.contains(':') && !safe_scheme) {
        return "#".to_string();
    }
    escape_html(trimmed)
}

fn push_fmt(output: &mut String, args: std::fmt::Arguments<'_>) {
    if output.write_fmt(args).is_err() {
        output.push_str("[formatting failed]");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn section(name: &str, count: usize) -> NavGroup {
        NavGroup {
            title: name.to_string(),
            items: (0..count)
                .map(|index| NavItem {
                    title: format!("Page {index}"),
                    path: format!("{name}/{index}"),
                    href: format!("/{name}/{index}/index.html"),
                    children: Vec::new(),
                    collapsed: None,
                    sticky_collapsed: None,
                })
                .collect(),
            collapsed: None,
            sticky_collapsed: None,
        }
    }

    #[test]
    fn scopes_large_auto_navigation_to_the_active_section() {
        let groups = vec![section("guide", 300), section("api", 300)];
        let html = generate_page_nav_html(&groups, "guide/42", true);

        assert_eq!(html.matches("class=\"nav-item\"").count(), 301);
        assert!(html.contains("class=\"nav-link active\">Page 42</a>"));
        assert!(html.contains("<div class=\"nav-title\">api</div>"));
        assert!(!html.contains("/api/42/index.html"));
    }

    #[test]
    fn keeps_large_manual_navigation_complete() {
        let groups = vec![section("guide", 300), section("api", 300)];
        let html = generate_page_nav_html(&groups, "guide/42", false);

        assert_eq!(html.matches("class=\"nav-item\"").count(), 600);
    }
}
