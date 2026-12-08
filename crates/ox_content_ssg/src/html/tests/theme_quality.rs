use super::super::{ENTRY_CSS, SSG_CSS, header_chrome::HEADER_CHROME_CSS};

const QUALITY_TOKENS: &[&str] = &[
    "--octc-color-on-primary:",
    "--octc-color-tip:",
    "--octc-color-info:",
    "--octc-color-warning:",
    "--octc-color-danger:",
    "--octc-color-success:",
    "--octc-toc-width:",
    "--octc-toc-gap:",
    "--octc-toc-pad-inline:",
    "--octc-focus-ring:",
    "--octc-focus-offset:",
    "--octc-motion-base:",
    "--octc-motion-ease:",
    "--octc-code-pad-block:",
    "--octc-code-pad-inline:",
    "--octc-table-cell-pad-block:",
    "--octc-table-cell-pad-inline:",
    "--octc-touch-target:",
];

#[test]
fn default_theme_exposes_quality_tokens() {
    for token in QUALITY_TOKENS {
        assert!(SSG_CSS.contains(token), "missing quality token {token}");
    }
    assert!(
        !SSG_CSS.contains("--octc-callout-accent: #")
            && !SSG_CSS.contains("--octc-badge-accent: #")
            && !SSG_CSS.contains("--octc-container-accent: #"),
        "status chrome must use semantic tokens instead of hex escapes"
    );
}

#[test]
fn default_theme_focus_and_reduced_motion_are_tokenized() {
    assert!(
        SSG_CSS.contains(":focus-visible {\n  outline: var(--octc-focus-ring);")
            && SSG_CSS.contains("outline-offset: var(--octc-focus-offset);"),
        "keyboard focus must share one tokenized ring"
    );
    assert!(
        SSG_CSS.contains(
            ".search-modal .search-input:focus,\n.search-modal .search-input:focus-visible {\n  outline: none;\n}"
        ),
        "the search field must not draw the focus ring inside the search modal"
    );
    assert!(
        SSG_CSS.contains("@media (prefers-reduced-motion: no-preference)")
            && SSG_CSS.contains("scroll-behavior: smooth;"),
        "smooth scrolling must opt in only when motion is allowed"
    );
    assert!(
        SSG_CSS.contains("@media (prefers-reduced-motion: reduce)")
            && SSG_CSS.contains("transition: none;")
            && SSG_CSS.contains("filter: none;"),
        "reduced motion must disable nav motion and code-line blur"
    );
    assert!(
        SSG_CSS.contains("transition: transform var(--octc-motion-base) var(--octc-motion-ease);"),
        "nav disclosure motion must use the shared motion tokens"
    );
}

#[test]
fn code_lines_reach_the_frame_and_keep_their_column() {
    assert!(
        SSG_CSS.contains("width: max-content;\n  min-width: 100%;"),
        "a line's background must reach the far edge of a block scrolled sideways"
    );
    assert!(
        SSG_CSS.contains("--octc-code-line-marker: 3px;")
            && SSG_CSS
                .contains("calc(var(--octc-code-line-indent) - var(--octc-code-line-marker));")
            && !SSG_CSS.contains("border-left: 3px solid var(--octc-color-code-line"),
        "a marker edge must not push a marked line's text out of its column"
    );
    assert!(
        SSG_CSS.contains(".content pre.ox-code-block .line:last-child:empty {\n  display: none;"),
        "the empty element after a trailing newline must not draw a phantom numbered line"
    );
    assert!(
        SSG_CSS.contains("direction: ltr;")
            && SSG_CSS.contains("tab-size: var(--octc-code-tab-size, 4);"),
        "code is laid out left to right on any page, with a readable tab width"
    );
    assert!(
        SSG_CSS.contains("@media (forced-colors: active)"),
        "marked lines must stay marked when forced colors drop their backgrounds"
    );
}

#[test]
fn code_table_and_mobile_nav_share_spacing_tokens() {
    assert!(
        SSG_CSS.contains(
            "padding: var(--octc-code-pad-block) var(--octc-code-pad-inline-end) var(--octc-code-pad-block)\n    var(--octc-code-pad-inline);"
        ) && SSG_CSS.contains(
            "padding: var(--octc-code-title-pad-block) var(--octc-code-pad-inline-end)\n    var(--octc-code-title-pad-block) var(--octc-code-pad-inline);"
        ) && SSG_CSS.contains(
            "padding-inline: var(--octc-code-pad-inline) var(--octc-code-pad-inline-end);"
        ) && SSG_CSS.contains(
            "margin: 0 calc(-1 * var(--octc-code-pad-inline-end)) 0 calc(-1 * var(--octc-code-pad-inline));"
        ) && SSG_CSS
            .contains("left: calc(var(--octc-code-pad-inline) - var(--octc-code-line-marker));"),
        "code frames, titles, lines, and line gutters must stay on one pad contract"
    );
    assert!(
        SSG_CSS.contains("--octc-code-pad-block: 1.1rem;")
            && SSG_CSS.contains("--octc-code-pad-inline: 1.15rem;")
            && SSG_CSS.contains("--octc-code-pad-block: 0.95rem;")
            && SSG_CSS.contains("--octc-code-pad-inline: 1rem;")
            && SSG_CSS.contains("--octc-code-pad-block: 0.9rem;")
            && SSG_CSS.contains("--octc-code-pad-inline: 0.95rem;"),
        "code blocks need readable padding on desktop and mobile"
    );
    assert!(
        SSG_CSS.contains(
            "padding: var(--octc-table-cell-pad-block) var(--octc-table-cell-pad-inline);"
        ),
        "table cells must use the shared cell-pad tokens"
    );
    assert!(
        SSG_CSS.contains("min-height: var(--octc-touch-target);"),
        "mobile nav targets must use the shared touch token"
    );
    assert!(
        !SSG_CSS.contains("padding: 0.85rem 0.95rem;")
            && !SSG_CSS.contains("padding: 0.78rem 0.85rem;")
            && !SSG_CSS.contains("padding: 0.375rem 0.5rem;"),
        "mobile breakpoints must retune tokens instead of restating pad literals"
    );
}

#[test]
fn right_toc_reserves_enough_width_for_its_rule_and_links() {
    assert!(
        SSG_CSS.contains("--octc-toc-width: 17rem;")
            && SSG_CSS.contains("--octc-toc-gap: 2.5rem;")
            && SSG_CSS.contains("--octc-toc-pad-inline: 1.25rem;"),
        "right-side outline width must be tokenized"
    );
    assert!(
        SSG_CSS.contains("width: var(--octc-toc-width);")
            && SSG_CSS.contains("calc(var(--octc-toc-pad-inline) + 0.25rem);")
            && SSG_CSS.contains(
                "border-left: 1px solid color-mix(in srgb, var(--octc-color-border) 58%, transparent);"
            )
            && SSG_CSS.contains("overflow-wrap: anywhere;"),
        "TOC rule must sit outside readable link padding"
    );
    assert!(
        SSG_CSS.contains("@media (min-width: 1480px)")
            && SSG_CSS
                .contains("padding-right: calc(var(--octc-toc-width) + var(--octc-toc-gap));")
            && !SSG_CSS.contains("width: 15rem;")
            && !SSG_CSS.contains("padding-right: 17rem;"),
        "TOC must only appear when enough right rail space is reserved"
    );
}

#[test]
fn code_block_affordances_keep_wrapping_and_targets_stable() {
    assert!(
        SSG_CSS.contains(".content pre.ox-code-block--wrap {\n  overflow-x: hidden;\n  white-space: pre-wrap;")
            && SSG_CSS.contains(".content pre.ox-code-block--wrap code,\n.content pre.ox-code-block--wrap .line {\n  white-space: inherit;\n  overflow-wrap: anywhere;")
            && SSG_CSS.contains(".content pre.ox-code-block--nowrap {\n  overflow-x: auto;\n  white-space: pre;"),
        "code wrap modes must choose either wrapping or horizontal scrolling explicitly"
    );
    assert!(
        SSG_CSS.contains(".content pre.ox-code-block .ox-code-line:target {")
            && SSG_CSS.contains("background: var(--octc-color-code-line-focus);")
            && SSG_CSS.contains("outline-offset: -1px;"),
        "line-link targets must reuse code focus tokens without shifting layout"
    );
}

#[test]
fn default_theme_replaces_on_primary_hex_escapes() {
    assert!(
        ENTRY_CSS.contains("color: var(--octc-color-on-primary);")
            && !ENTRY_CSS.contains("color: #ffffff")
            && !ENTRY_CSS.contains("color: #fff"),
        "entry chrome must put on-primary ink on brand fills"
    );
    assert!(
        HEADER_CHROME_CSS.contains("color: var(--octc-color-on-primary);")
            && !HEADER_CHROME_CSS.contains("color: #fff"),
        "announcement chrome must use on-primary instead of hardcoded white"
    );
}

#[test]
fn default_theme_css_payload_stays_visible() {
    let bytes = SSG_CSS.len();
    assert!(bytes > 40_000, "default stylesheet is unexpectedly small: {bytes}");
    assert!(bytes < 90_000, "default stylesheet grew past the visible budget: {bytes}");
}

#[test]
fn entry_hero_shows_one_theme_image_per_scheme() {
    // `.hero-image img { display: block }` outranks the base `.theme-asset--dark`
    // toggle, so the entry stylesheet must hide the other scheme's image itself.
    assert!(
        ENTRY_CSS.contains(
            ".hero-image img.theme-asset--dark,\n[data-theme=\"dark\"] .hero-image img.theme-asset--light {\n  display: none;\n}"
        ) && ENTRY_CSS
            .contains("[data-theme=\"dark\"] .hero-image img.theme-asset--dark {\n  display: block;\n}"),
        "an explicit data-theme must show exactly one hero image"
    );
    assert!(
        ENTRY_CSS.contains(
            ":root:not([data-theme=\"light\"]) .hero-image img.theme-asset--light {\n    display: none;"
        ) && ENTRY_CSS.contains(
            ":root:not([data-theme=\"light\"]) .hero-image img.theme-asset--dark {\n    display: block;"
        ),
        "the system color scheme must show exactly one hero image"
    );
}
