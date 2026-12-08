//! Grammars for templates, configuration formats and further languages.

use super::{Embedded, Grammar};
use crate::query::Recipe;

/// Svelte's query opens with `; inherits: html`, which only Neovim acts on:
/// the crate ships the Svelte additions and none of the HTML they extend, so
/// on their own they color `{#if}` and leave every tag and attribute plain.
///
/// Its `(raw_text) @none` is dropped. The reset would open at the same byte
/// as the first token of the script injected into that text, and the two runs
/// would cross.
fn svelte_highlights() -> String {
    format!(
        "{}\n{}\n{}",
        tree_sitter_html::HIGHLIGHTS_QUERY,
        include_str!("../../queries/extra/html.scm"),
        tree_sitter_svelte_ng::HIGHLIGHTS_QUERY.replace("(raw_text) @none", ""),
    )
}

/// Svelte, with its `<script>`, its `<style>` and the expressions in
/// `{count > 0}` and `{#if ready}` handed to the languages a document's
/// `lang` attributes name.
fn svelte_config(embedded: Embedded) -> Option<tree_sitter_highlight::HighlightConfiguration> {
    let injections = format!(
        "((script_element (raw_text) @injection.content) (#set! injection.language \"{script}\"))\n\
         ((style_element (raw_text) @injection.content) (#set! injection.language \"{style}\"))\n\
         ((svelte_raw_text) @injection.content (#set! injection.language \"{script}\"))",
        script = embedded.script,
        style = embedded.style,
    );
    crate::query::configure(
        &tree_sitter_svelte_ng::LANGUAGE.into(),
        "svelte",
        &crate::query::Queries {
            highlights: &svelte_highlights(),
            injections: &injections,
            locals: "",
        },
        Recipe::MARKUP,
    )
}

/// One pattern in the shipped query is not valid query syntax, and a query
/// that fails to compile takes the whole language with it.
fn solidity_highlights() -> String {
    tree_sitter_solidity::HIGHLIGHT_QUERY.replace(
        "(struct_expression type: ((expression(identifier)) @type .))",
        "(struct_expression type: (expression (identifier) @type))",
    )
}

pub(super) fn grammars() -> &'static [Grammar] {
    &[
        grammar!(
            "scss",
            ["scss"],
            tree_sitter_scss::language(),
            include_str!("../../queries/scss-highlights.scm"),
            "",
            "",
        ),
        Grammar {
            name: "svelte",
            aliases: &["svelte"],
            build: || svelte_config(Embedded::DEFAULT),
            embedded: Some(svelte_config),
        },
        grammar!(
            "astro",
            ["astro"],
            tree_sitter_astro_next::LANGUAGE,
            tree_sitter_astro_next::HIGHLIGHTS_QUERY,
            include_str!("../../queries/astro-injections.scm"),
            "",
            Recipe::MARKUP,
        ),
        grammar!(
            "erb",
            ["erb", "rhtml"],
            tree_sitter_embedded_template::LANGUAGE,
            tree_sitter_embedded_template::HIGHLIGHTS_QUERY,
            tree_sitter_embedded_template::INJECTIONS_ERB_QUERY,
            "",
            Recipe::MARKUP,
        ),
        grammar!(
            "ejs",
            ["ejs"],
            tree_sitter_embedded_template::LANGUAGE,
            tree_sitter_embedded_template::HIGHLIGHTS_QUERY,
            tree_sitter_embedded_template::INJECTIONS_EJS_QUERY,
            "",
            Recipe::MARKUP,
        ),
        grammar!(
            "jinja",
            ["jinja", "jinja2", "j2", "nunjucks", "njk"],
            tree_sitter_jinja::language(),
            include_str!("../../queries/jinja-highlights.scm"),
            "",
            "",
        ),
        grammar!(
            "heex",
            ["heex"],
            tree_sitter_heex::LANGUAGE,
            tree_sitter_heex::HIGHLIGHTS_QUERY,
            tree_sitter_heex::INJECTIONS_QUERY,
            "",
            Recipe::MARKUP,
        ),
        grammar!(
            "dart",
            ["dart"],
            tree_sitter_dart::LANGUAGE,
            tree_sitter_dart::HIGHLIGHTS_QUERY,
            "",
            "",
        ),
        grammar!(
            "perl",
            ["perl", "pl", "pm"],
            tree_sitter_perl::LANGUAGE,
            include_str!("../../queries/perl-highlights.scm"),
            "",
            "",
        ),
        grammar!(
            "erlang",
            ["erlang", "erl", "hrl"],
            tree_sitter_erlang::LANGUAGE,
            tree_sitter_erlang::HIGHLIGHTS_QUERY,
            "",
            "",
        ),
        grammar!(
            "elm",
            ["elm"],
            tree_sitter_elm::LANGUAGE,
            tree_sitter_elm::HIGHLIGHTS_QUERY,
            "",
            "",
            Recipe::CODE.extra(include_str!("../../queries/extra/elm.scm")),
        ),
        grammar!(
            "gleam",
            ["gleam"],
            tree_sitter_gleam::LANGUAGE,
            tree_sitter_gleam::HIGHLIGHT_QUERY,
            "",
            "",
        ),
        grammar!(
            "solidity",
            ["solidity", "sol"],
            tree_sitter_solidity::LANGUAGE,
            solidity_highlights(),
            "",
            "",
            Recipe::CODE.extra(include_str!("../../queries/extra/solidity.scm")),
        ),
        grammar!(
            "groovy",
            ["groovy", "gradle"],
            tree_sitter_groovy::LANGUAGE,
            tree_sitter_java::HIGHLIGHTS_QUERY,
            "",
            "",
            Recipe::CODE.extra(concat!(
                include_str!("../../queries/extra/java.scm"),
                "\n",
                include_str!("../../queries/extra/groovy.scm"),
            )),
        ),
        grammar!(
            "gdscript",
            ["gdscript", "gd"],
            tree_sitter_gdscript::LANGUAGE,
            include_str!("../../queries/gdscript-highlights.scm"),
            "",
            "",
        ),
        grammar!(
            "luau",
            ["luau"],
            tree_sitter_luau::LANGUAGE,
            tree_sitter_luau::HIGHLIGHTS_QUERY,
            "",
            "",
        ),
        grammar!(
            "scheme",
            ["scheme", "scm"],
            tree_sitter_scheme::LANGUAGE,
            tree_sitter_scheme::HIGHLIGHTS_QUERY,
            "",
            "",
        ),
        grammar!(
            "elisp",
            ["elisp", "emacs-lisp", "el"],
            tree_sitter_elisp::LANGUAGE,
            tree_sitter_elisp::HIGHLIGHTS_QUERY,
            "",
            "",
        ),
        grammar!(
            "matlab",
            ["matlab", "octave"],
            tree_sitter_matlab::LANGUAGE,
            include_str!("../../queries/matlab-highlights.scm"),
            "",
            "",
        ),
        grammar!(
            "starlark",
            ["starlark", "bazel", "bzl"],
            tree_sitter_starlark::LANGUAGE,
            tree_sitter_starlark::HIGHLIGHTS_QUERY,
            "",
            "",
        ),
        grammar!(
            "batch",
            ["batch", "bat", "cmd", "dosbatch"],
            tree_sitter_batch::LANGUAGE,
            tree_sitter_batch::HIGHLIGHTS_QUERY,
            "",
            "",
        ),
        grammar!(
            "asm",
            ["asm", "assembly", "nasm"],
            tree_sitter_asm::LANGUAGE,
            tree_sitter_asm::HIGHLIGHTS_QUERY,
            "",
            "",
        ),
        grammar!(
            "proto",
            ["proto", "protobuf", "proto3"],
            tree_sitter_proto::LANGUAGE,
            tree_sitter_proto::HIGHLIGHTS_QUERY,
            "",
            "",
        ),
        grammar!(
            "prisma",
            ["prisma"],
            tree_sitter_prisma_io::LANGUAGE,
            include_str!("../../queries/prisma-highlights.scm"),
            "",
            "",
        ),
        grammar!(
            "bicep",
            ["bicep"],
            tree_sitter_bicep::LANGUAGE,
            tree_sitter_bicep::HIGHLIGHTS_QUERY,
            "",
            "",
        ),
        grammar!(
            "nginx",
            ["nginx"],
            tree_sitter_nginx::LANGUAGE,
            include_str!("../../queries/nginx-highlights.scm"),
            "",
            "",
        ),
        grammar!(
            "kdl",
            ["kdl"],
            tree_sitter_kdl::LANGUAGE,
            tree_sitter_kdl::HIGHLIGHTS_QUERY,
            "",
            "",
        ),
        grammar!(
            "ini",
            ["ini", "cfg", "npmrc", "editorconfig", "gitconfig"],
            tree_sitter_ini::LANGUAGE,
            tree_sitter_ini::HIGHLIGHTS_QUERY,
            "",
            "",
            Recipe::MARKUP,
        ),
        grammar!(
            "properties",
            ["properties", "dotenv", "env", ".env"],
            tree_sitter_properties::LANGUAGE,
            tree_sitter_properties::HIGHLIGHTS_QUERY,
            "",
            "",
            Recipe::MARKUP,
        ),
        grammar!(
            "requirements",
            ["requirements", "pip-requirements"],
            tree_sitter_requirements::LANGUAGE,
            tree_sitter_requirements::HIGHLIGHTS_QUERY,
            "",
            "",
            Recipe::MARKUP,
        ),
        grammar!(
            "regex",
            ["regex", "regexp"],
            tree_sitter_regex::LANGUAGE,
            tree_sitter_regex::HIGHLIGHTS_QUERY,
            "",
            "",
            Recipe::MARKUP,
        ),
    ]
}
