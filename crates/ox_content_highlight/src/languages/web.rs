//! JavaScript family and adjacent web grammars.

use super::{Embedded, Grammar};
use crate::query::Recipe;

const JAVASCRIPT_EXTRA: &str = concat!(
    include_str!("../../queries/extra/javascript.scm"),
    "\n",
    include_str!("../../queries/extra/jsx.scm"),
);
const TYPESCRIPT_EXTRA: &str = concat!(
    include_str!("../../queries/extra/javascript.scm"),
    "\n",
    include_str!("../../queries/extra/typescript.scm"),
);
const TSX_EXTRA: &str = concat!(
    include_str!("../../queries/extra/javascript.scm"),
    "\n",
    include_str!("../../queries/extra/jsx.scm"),
    "\n",
    include_str!("../../queries/extra/typescript.scm"),
);

/// TypeScript ships only the declarations it adds to JavaScript, so its
/// queries are meaningless without the JavaScript ones in front. Without this
/// concatenation a TypeScript block highlights as plain foreground text —
/// every keyword and comment silently unmatched.
fn typescript_highlights() -> String {
    format!(
        "{}\n{}",
        tree_sitter_javascript::HIGHLIGHT_QUERY,
        tree_sitter_typescript::HIGHLIGHTS_QUERY,
    )
}

/// TSX additionally needs the JSX declarations.
fn tsx_highlights() -> String {
    format!(
        "{}\n{}\n{}",
        tree_sitter_javascript::HIGHLIGHT_QUERY,
        tree_sitter_javascript::JSX_HIGHLIGHT_QUERY,
        tree_sitter_typescript::HIGHLIGHTS_QUERY,
    )
}

/// JSX is valid in plain `.js`/`.jsx`, so the base grammar carries it too.
fn javascript_highlights() -> String {
    format!(
        "{}\n{}",
        tree_sitter_javascript::HIGHLIGHT_QUERY,
        tree_sitter_javascript::JSX_HIGHLIGHT_QUERY,
    )
}

fn typescript_locals() -> String {
    format!("{}\n{}", tree_sitter_javascript::LOCALS_QUERY, tree_sitter_typescript::LOCALS_QUERY)
}

/// HTML, with its `<script>` and `<style>` handed to the languages a
/// document's `lang` attributes name.
fn html_config(embedded: Embedded) -> Option<tree_sitter_highlight::HighlightConfiguration> {
    let injections = format!(
        "((script_element (raw_text) @injection.content) (#set! injection.language \"{}\"))\n\
         ((style_element (raw_text) @injection.content) (#set! injection.language \"{}\"))",
        embedded.script, embedded.style,
    );
    crate::query::configure(
        &tree_sitter_html::LANGUAGE.into(),
        "html",
        &crate::query::Queries {
            highlights: tree_sitter_html::HIGHLIGHTS_QUERY,
            injections: &injections,
            locals: "",
        },
        Recipe::MARKUP.extra(include_str!("../../queries/extra/html.scm")),
    )
}

pub(super) fn grammars() -> &'static [Grammar] {
    &[
        grammar!(
            "typescript",
            ["typescript", "ts", "cts", "mts"],
            tree_sitter_typescript::LANGUAGE_TYPESCRIPT,
            typescript_highlights(),
            tree_sitter_javascript::INJECTIONS_QUERY,
            typescript_locals(),
            Recipe::CODE.extra(TYPESCRIPT_EXTRA),
        ),
        grammar!(
            "tsx",
            ["tsx", "typescriptreact"],
            tree_sitter_typescript::LANGUAGE_TSX,
            tsx_highlights(),
            tree_sitter_javascript::INJECTIONS_QUERY,
            typescript_locals(),
            Recipe::CODE.extra(TSX_EXTRA),
        ),
        grammar!(
            "javascript",
            ["javascript", "js", "cjs", "mjs", "jsx", "javascriptreact", "flow"],
            tree_sitter_javascript::LANGUAGE,
            javascript_highlights(),
            tree_sitter_javascript::INJECTIONS_QUERY,
            tree_sitter_javascript::LOCALS_QUERY,
            Recipe::CODE.extra(JAVASCRIPT_EXTRA),
        ),
        grammar!(
            "json",
            ["json", "jsonc", "json5", "webmanifest"],
            tree_sitter_json::LANGUAGE,
            tree_sitter_json::HIGHLIGHTS_QUERY,
            "",
            "",
            Recipe::CODE.first_wins(),
        ),
        grammar!(
            "css",
            ["css"],
            tree_sitter_css::LANGUAGE,
            tree_sitter_css::HIGHLIGHTS_QUERY,
            "",
            "",
            Recipe::CODE.extra(include_str!("../../queries/extra/css.scm")),
        ),
        grammar!(
            "less",
            ["less"],
            tree_sitter_less::language(),
            include_str!("../../queries/less-highlights.scm"),
            "",
            "",
        ),
        // `mdx` is here rather than with JavaScript because MDX is not
        // JavaScript. A document may hold adjacent top-level elements —
        // `<A />` on one line, `<B />` on the next — which MDX reads as two
        // blocks and JavaScript reads as one expression: `(<A />) < B / …`,
        // because automatic semicolon insertion will not break before `<`.
        // The JavaScript grammar therefore mis-tokenised every second element
        // as comparison and division operators. No native MDX grammar is
        // published, and HTML tokenises component tags consistently, so MDX's
        // `import` / `export` and `{expression}` parts stay plain rather than
        // being coloured wrongly.
        Grammar {
            name: "html",
            aliases: &["html", "vue", "angular", "mdx"],
            build: || html_config(Embedded::DEFAULT),
            embedded: Some(html_config),
        },
    ]
}
