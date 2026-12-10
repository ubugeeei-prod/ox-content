//! The sidebar rendered once per batch of pages.

use std::cell::RefCell;

use rustc_hash::FxHashMap;

use super::NavGroup;
use super::nav::{Active, generate_page_nav_html, render_rendition, scoped_group};

/// The navigation a page is rendered with.
pub(super) enum Sidebar<'a> {
    /// Rendered for this page alone.
    Direct { nav_groups: &'a [NavGroup], auto_navigation: bool },
    /// Shared by a batch of pages.
    Cached(&'a SidebarCache<'a>),
}

impl<'a> Sidebar<'a> {
    pub(super) fn nav_groups(&self) -> &'a [NavGroup] {
        match self {
            Self::Direct { nav_groups, .. } => nav_groups,
            Self::Cached(cache) => cache.nav_groups,
        }
    }

    pub(super) fn html(&self, current_path: &str) -> String {
        match self {
            Self::Direct { nav_groups, auto_navigation } => {
                generate_page_nav_html(nav_groups, current_path, *auto_navigation)
            }
            Self::Cached(cache) => cache.html(current_path),
        }
    }
}

/// Sidebar HTML shared by every page of one build.
///
/// A sidebar lists every page, so rendering it for each page is quadratic in
/// the page count: an 800-page site formatted 640,000 links, and most of the
/// build's page-generation time went there. Two pages' sidebars differ only
/// in which link carries the `active` class, so each distinct sidebar — the
/// full one, or one per section when a large inferred sidebar is scoped — is
/// rendered once with every link's class position recorded, and a page is a
/// copy with the class put back in.
pub struct SidebarCache<'a> {
    nav_groups: &'a [NavGroup],
    auto_navigation: bool,
    renditions: RefCell<FxHashMap<Option<usize>, Rendition>>,
}

/// One rendered sidebar and the positions its links' `active` class goes at.
struct Rendition {
    html: String,
    /// Insertion offsets into `html`, in ascending order, by page path.
    slots: FxHashMap<String, Vec<usize>>,
}

impl<'a> SidebarCache<'a> {
    /// A cache for pages whose sidebar is `nav_groups`.
    #[must_use]
    pub fn new(nav_groups: &'a [NavGroup], auto_navigation: bool) -> Self {
        Self { nav_groups, auto_navigation, renditions: RefCell::default() }
    }

    /// The sidebar HTML for the page at `current_path`.
    fn html(&self, current_path: &str) -> String {
        let key = scoped_group(self.nav_groups, current_path, self.auto_navigation);
        let mut renditions = self.renditions.borrow_mut();
        let rendition = renditions.entry(key).or_insert_with(|| self.render(key));
        rendition.for_page(current_path)
    }

    fn render(&self, active_group: Option<usize>) -> Rendition {
        let mut html = String::new();
        let mut recorded = Vec::new();
        render_rendition(
            &mut html,
            self.nav_groups,
            active_group,
            &mut Active::Record(&mut recorded),
        );
        let mut slots: FxHashMap<String, Vec<usize>> = FxHashMap::default();
        for (path, offset) in recorded {
            slots.entry(path).or_default().push(offset);
        }
        Rendition { html, slots }
    }
}

impl Rendition {
    fn for_page(&self, current_path: &str) -> String {
        let Some(offsets) = self.slots.get(current_path) else {
            return self.html.clone();
        };
        let class = super::nav::ACTIVE_CLASS;
        let mut html = String::with_capacity(self.html.len() + offsets.len() * class.len());
        let mut copied = 0;
        for &offset in offsets {
            html.push_str(&self.html[copied..offset]);
            html.push_str(class);
            copied = offset;
        }
        html.push_str(&self.html[copied..]);
        html
    }
}

#[cfg(test)]
mod tests {
    use super::super::nav::generate_page_nav_html;
    use super::super::{NavGroup, NavItem};
    use super::SidebarCache;

    fn item(path: &str, children: Vec<NavItem>) -> NavItem {
        NavItem {
            title: format!("<{path}>"),
            path: path.to_string(),
            href: format!("/{path}/index.html"),
            children,
            collapsed: None,
            sticky_collapsed: Some(true),
        }
    }

    fn section(name: &str, count: usize) -> NavGroup {
        NavGroup {
            title: name.to_string(),
            items: (0..count).map(|index| item(&format!("{name}/{index}"), Vec::new())).collect(),
            collapsed: None,
            sticky_collapsed: None,
        }
    }

    fn assert_matches_direct_render(groups: &[NavGroup], paths: &[&str], auto_navigation: bool) {
        let cache = SidebarCache::new(groups, auto_navigation);
        for path in paths {
            assert_eq!(
                cache.html(path),
                generate_page_nav_html(groups, path, auto_navigation),
                "sidebar for {path:?} (auto_navigation: {auto_navigation})"
            );
        }
    }

    #[test]
    fn matches_the_direct_render_for_every_page() {
        let mut groups = vec![section("guide", 4), section("api", 3)];
        groups[0].items.push(item("guide/nested", vec![item("guide/nested/a", Vec::new())]));
        // The same page listed twice, and a group header without a page.
        groups[1].items.push(item("guide/1", Vec::new()));
        groups[1].items.push(item("", vec![item("api/deep", Vec::new())]));
        groups[1].collapsed = Some(false);
        let paths =
            ["guide/0", "guide/1", "guide/nested", "guide/nested/a", "api/deep", "", "missing"];
        assert_matches_direct_render(&groups, &paths, false);
        assert_matches_direct_render(&groups, &paths, true);
    }

    #[test]
    fn matches_the_direct_render_when_large_sidebars_are_scoped() {
        let groups = vec![section("guide", 300), section("api", 300)];
        let paths = ["guide/42", "api/0", "api/299", "elsewhere"];
        assert_matches_direct_render(&groups, &paths, true);
        assert_matches_direct_render(&groups, &paths, false);
    }
}
