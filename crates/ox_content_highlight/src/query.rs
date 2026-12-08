//! Turning a grammar's shipped queries into one this highlighter can trust.
//!
//! Grammar crates ship whatever `highlights.scm` their authors use, and those
//! files assume a consumer this crate is not. Three assumptions break
//! silently — each produces valid markup with the wrong colors, never an
//! error — so they are repaired here rather than per grammar:
//!
//! - **Editor-only syntax.** `@spell` after `@comment` erased the comment's
//!   color, and `#lua-match?` matched everything. [`sanitize`] rewrites both.
//! - **Precedence.** Tree-sitter used to keep the first pattern matching a
//!   node and now keeps the last; a query still ordered for the old rule
//!   resolves every node to its most generic pattern. [`order`] reverses it.
//! - **Sparse coverage.** Many queries never mention `=`, `(` or a keyword,
//!   so the same `=` was red in TypeScript and plain in Rust. [`prelude`]
//!   derives a baseline for every token from the grammar's symbol table.

mod order;
mod prelude;
mod sanitize;

use tree_sitter::Language;
use tree_sitter_highlight::HighlightConfiguration;

use self::order::reverse_patterns;
use self::prelude::token_prelude;
use self::sanitize::sanitize;
use crate::theme::CAPTURE_NAMES;

/// How one grammar's shipped query is turned into the one that runs.
#[derive(Clone, Copy)]
pub struct Recipe {
    /// Alphabetic tokens become `@keyword`.
    pub keywords: bool,
    /// Symbolic tokens become `@operator`.
    pub operators: bool,
    /// Brackets and separators become `@punctuation.*`.
    pub punctuation: bool,
    /// The shipped query was written for a highlighter that kept the *first*
    /// matching pattern, so its patterns are applied in reverse.
    pub first_wins: bool,
    /// Patterns appended after the shipped query, where they take precedence.
    pub extra: &'static str,
}

impl Recipe {
    /// A programming language: keywords, operators and punctuation.
    pub const CODE: Self =
        Self { keywords: true, operators: true, punctuation: true, first_wins: false, extra: "" };
    /// Markup and data, where a `-` or a `#` is structure rather than an
    /// operator and the grammar's own query is the only safe authority.
    pub const MARKUP: Self = Self {
        keywords: false,
        operators: false,
        punctuation: false,
        first_wins: false,
        extra: "",
    };
    /// The same recipe for a query written first-match-wins.
    pub const fn first_wins(self) -> Self {
        Self { first_wins: true, ..self }
    }

    /// The same recipe with `extra` appended to the shipped query.
    pub const fn extra(self, extra: &'static str) -> Self {
        Self { extra, ..self }
    }
}

/// Grammars whose full recipe failed to compile, for the tests to report.
#[cfg(test)]
pub static FALLBACKS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// One grammar's queries, as its crate ships them.
pub struct Queries<'a> {
    pub highlights: &'a str,
    pub injections: &'a str,
    pub locals: &'a str,
}

/// Builds the configuration every block of `name` is highlighted with.
pub fn configure(
    language: &Language,
    name: &str,
    queries: &Queries<'_>,
    recipe: Recipe,
) -> Option<HighlightConfiguration> {
    let shipped = sanitize(queries.highlights);
    let shipped = if recipe.first_wins { reverse_patterns(&shipped) } else { shipped };
    let extra = sanitize(recipe.extra);
    let injections = sanitize(queries.injections);
    let locals = sanitize(queries.locals);
    let prelude = token_prelude(language, recipe);

    let build = |highlights: &str| {
        HighlightConfiguration::new(language.clone(), name, highlights, &injections, &locals).ok()
    };
    // A grammar's own query still highlights the block if this crate's
    // additions ever stop compiling against it — after a grammar upgrade
    // renames a node, say. The tests fail on that fallback so it is noticed;
    // a reader's page is not where it should be discovered.
    let mut config = build(&format!("{prelude}\n{shipped}\n{extra}")).or_else(|| {
        #[cfg(test)]
        FALLBACKS.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(name.to_string());
        build(&shipped)
    })?;
    config.configure(CAPTURE_NAMES);
    Some(config)
}
