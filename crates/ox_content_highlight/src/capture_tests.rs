//! Every capture a bundled grammar uses has to mean something here.
//!
//! A capture name this crate does not list is not an error to tree-sitter: it
//! resolves to nothing and the text stays at the foreground color. That is
//! how `if` in Lua, `true` in YAML and every comment in SQL shipped
//! unhighlighted — their queries said `@conditional`, `@boolean` and
//! `@comment @spell`. These tests turn that silence into a failure.

use crate::languages::all_configs;
use crate::query::FALLBACKS;
use crate::theme::{CAPTURE_NAMES, token_for};

/// Captures that are deliberately left at the foreground color.
const PLAIN: &[&str] = &[
    // An identifier nothing more specific claimed.
    "variable",
    // Parse errors and diagnostics are not styled: a snippet in documentation
    // is allowed to be a fragment.
    "error",
    "warning",
    // Prose, and the text between tags.
    "text",
    "markup",
    "text.danger",
    "text.warning",
    "text.note",
    // Whole expressions a query names without meaning to color them.
    "array",
    "assignvalue",
    "meta.import.elm",
    // Helper captures a predicate reads; the pattern's other capture paints.
    "clean",
    "glimmer",
    "source.glsl",
];

/// The entry of [`CAPTURE_NAMES`] tree-sitter resolves `capture` to.
fn resolve(capture: &str) -> Option<&'static str> {
    let parts: Vec<&str> = capture.split('.').collect();
    let mut best = None;
    let mut best_len = 0;
    for name in CAPTURE_NAMES {
        let len = name.split('.').count();
        if len > best_len && name.split('.').all(|part| parts.contains(&part)) {
            best = Some(*name);
            best_len = len;
        }
    }
    best
}

#[test]
fn every_grammar_builds_from_its_full_recipe() {
    let missing: Vec<&str> =
        all_configs().filter(|(_, config)| config.is_none()).map(|(name, _)| name).collect();
    assert!(missing.is_empty(), "grammars that failed to build: {missing:?}");

    let fallbacks = FALLBACKS.lock().expect("no test panics while holding the lock").clone();
    assert!(
        fallbacks.is_empty(),
        "grammars whose prelude or extra query no longer compiles: {fallbacks:?}",
    );
}

#[test]
fn every_capture_resolves_to_a_token_or_is_deliberately_plain() {
    let mut unknown = Vec::new();
    for (grammar, config) in all_configs() {
        let Some(config) = config else { continue };
        for capture in config.names() {
            if capture.starts_with('_')
                || capture.starts_with("injection.")
                || capture.starts_with("local.")
                || PLAIN.contains(capture)
            {
                continue;
            }
            if resolve(capture).is_none() {
                unknown.push(format!("{grammar}: @{capture}"));
            }
        }
    }
    assert!(
        unknown.is_empty(),
        "captures that resolve to nothing; map them in theme.rs or list them as plain:\n{}",
        unknown.join("\n"),
    );
}

#[test]
fn listed_names_are_either_painted_or_resets() {
    // A name in the list that paints nothing is only right for the two that
    // exist to reset a region to the foreground.
    for name in CAPTURE_NAMES {
        if token_for(name).is_none() {
            assert!(matches!(*name, "embedded" | "none"), "{name} is listed but paints nothing");
        }
    }
}

#[test]
fn keyword_wins_its_ties() {
    // `@keyword.function` shares one part with each; listing `keyword` first
    // is what keeps `func` and `function` from being painted as functions.
    assert_eq!(resolve("keyword.function"), Some("keyword"));
    assert_eq!(resolve("keyword.operator"), Some("keyword"));
    assert_eq!(resolve("string.special.key"), Some("string.special.key"));
    assert_eq!(resolve("variable.other.member"), Some("variable.member"));
}
