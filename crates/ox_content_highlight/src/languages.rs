//! Grammar registry.
//!
//! Each entry owns a configured [`HighlightConfiguration`], built once and
//! reused for every block in the process. Building one parses the grammar's
//! highlight queries, which is the only meaningful setup cost — about 25 ms
//! for the whole set, against 153 ms for the previous highlighter's grammars.

use std::sync::{Mutex, OnceLock, PoisonError};

use tree_sitter_highlight::HighlightConfiguration;

/// A language this crate can highlight.
#[derive(Clone, Copy)]
struct Grammar {
    /// Canonical name, also the name tree-sitter reports for injections.
    name: &'static str,
    /// Every alias a fenced code block may spell it as, canonical name first.
    aliases: &'static [&'static str],
    build: fn() -> Option<HighlightConfiguration>,
    /// For a single-file component format, builds the configuration whose
    /// `<script>` and `<style>` are the languages a document asks for.
    embedded: Option<fn(Embedded) -> Option<HighlightConfiguration>>,
}

/// The languages a single-file component embeds.
///
/// `<script setup lang="ts">` is TypeScript and `<style lang="scss">` is
/// SCSS, but an injection query cannot say "a script *without* a `lang`": it
/// can only add a second pattern for the scripts that have one, and both then
/// match. The block was parsed twice, once as JavaScript, and the JavaScript
/// reading painted `<T>` as a JSX tag over the correct one. So the choice is
/// made once per document, before the query runs, and each combination gets
/// its own configuration.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Embedded {
    pub script: &'static str,
    pub style: &'static str,
}

impl Embedded {
    pub const DEFAULT: Self = Self { script: "javascript", style: "css" };

    /// Reads the `lang` of the first `<script>` and `<style>` that name one.
    fn detect(code: &str) -> Self {
        let script = match tag_lang(code, "<script") {
            Some("ts" | "typescript") => "typescript",
            Some("tsx") => "tsx",
            _ => Self::DEFAULT.script,
        };
        let style = match tag_lang(code, "<style") {
            Some("scss" | "sass") => "scss",
            Some("less") => "less",
            _ => Self::DEFAULT.style,
        };
        Self { script, style }
    }
}

/// The value of the `lang` attribute on the first `open` tag that has one.
fn tag_lang<'a>(code: &'a str, open: &str) -> Option<&'a str> {
    let mut rest = code;
    while let Some(at) = rest.find(open) {
        let tag = &rest[at + open.len()..];
        let tag = &tag[..tag.find('>').unwrap_or(tag.len())];
        if let Some(lang) = tag.find("lang=") {
            let value = tag[lang + "lang=".len()..].trim_start_matches(['"', '\'']);
            let end = value
                .find(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '-'))
                .unwrap_or(value.len());
            if end > 0 {
                return Some(&value[..end]);
            }
        }
        rest = &rest[at + open.len()..];
    }
    None
}

macro_rules! grammar {
    ($name:literal, [$($alias:literal),* $(,)?], $lang:expr, $highlights:expr, $injections:expr, $locals:expr $(,)?) => {
        grammar!(
            $name,
            [$($alias),*],
            $lang,
            $highlights,
            $injections,
            $locals,
            $crate::query::Recipe::CODE
        )
    };
    ($name:literal, [$($alias:literal),* $(,)?], $lang:expr, $highlights:expr, $injections:expr, $locals:expr, $tokens:expr $(,)?) => {
        Grammar {
            name: $name,
            aliases: &[$($alias),*],
            build: || {
                let language: ::tree_sitter::Language = $lang.into();
                $crate::query::configure(
                    &language,
                    $name,
                    &$crate::query::Queries {
                        highlights: ::std::convert::AsRef::<str>::as_ref(&$highlights),
                        injections: ::std::convert::AsRef::<str>::as_ref(&$injections),
                        locals: ::std::convert::AsRef::<str>::as_ref(&$locals),
                    },
                    $tokens,
                )
            },
            embedded: None,
        }
    };
}

mod extra;
mod markup;
mod more;
mod systems;
mod web;

fn grammars() -> impl Iterator<Item = &'static Grammar> {
    web::grammars()
        .iter()
        .chain(systems::grammars().iter())
        .chain(markup::grammars().iter())
        .chain(extra::grammars().iter())
        .chain(more::grammars().iter())
}

/// Configurations indexed the same way as [`grammars`], built on first use.
fn configs() -> &'static [OnceLock<Option<HighlightConfiguration>>] {
    static CONFIGS: OnceLock<Vec<OnceLock<Option<HighlightConfiguration>>>> = OnceLock::new();
    CONFIGS.get_or_init(|| grammars().map(|_| OnceLock::new()).collect())
}

/// Configurations for the non-default [`Embedded`] combinations, by grammar.
///
/// A handful exist at most — three scripts by three styles per component
/// format — and each is built on first use and kept for the process, like
/// the entries in [`configs`].
type Variants = Mutex<Vec<(usize, Embedded, Option<&'static HighlightConfiguration>)>>;

fn variant(
    index: usize,
    embedded: Embedded,
    build: fn(Embedded) -> Option<HighlightConfiguration>,
) -> Option<&'static HighlightConfiguration> {
    static VARIANTS: OnceLock<Variants> = OnceLock::new();
    let mut variants =
        VARIANTS.get_or_init(Mutex::default).lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((_, _, config)) =
        variants.iter().find(|(at, known, _)| *at == index && *known == embedded)
    {
        return *config;
    }
    let config = build(embedded).map(|config| &*Box::leak(Box::new(config)));
    variants.push((index, embedded, config));
    config
}

/// The configuration for `code` tagged `lang`, or `None` when no grammar
/// claims the tag.
///
/// Only the grammar a document actually uses is built, so a page of shell
/// snippets never pays for the TypeScript queries.
pub fn config_for(lang: &str, code: &str) -> Option<&'static HighlightConfiguration> {
    let (index, grammar) = grammars().enumerate().find(|(_, grammar)| {
        grammar.aliases.iter().any(|alias| alias.eq_ignore_ascii_case(lang))
    })?;
    if let Some(build) = grammar.embedded {
        let embedded = Embedded::detect(code);
        if embedded != Embedded::DEFAULT {
            return variant(index, embedded, build);
        }
    }
    configs()[index].get_or_init(grammar.build).as_ref()
}

/// Resolves a grammar for an injected region.
///
/// An injection names its language however the source spelled it — a fenced
/// block inside Markdown says `ts`, not `typescript` — so this has to match
/// aliases too. Matching only the canonical name leaves injected regions
/// silently unhighlighted.
pub fn config_by_name(name: &str) -> Option<&'static HighlightConfiguration> {
    let (index, grammar) = grammars().enumerate().find(|(_, grammar)| {
        grammar.name == name || grammar.aliases.iter().any(|alias| alias.eq_ignore_ascii_case(name))
    })?;
    configs()[index].get_or_init(grammar.build).as_ref()
}

/// Every grammar's default configuration, by canonical name.
#[cfg(test)]
pub fn all_configs() -> impl Iterator<Item = (&'static str, Option<&'static HighlightConfiguration>)>
{
    grammars().enumerate().map(|(index, grammar)| {
        (grammar.name, configs()[index].get_or_init(grammar.build).as_ref())
    })
}

/// Each grammar's fence tags, canonical name first.
#[cfg(test)]
pub fn all_aliases() -> impl Iterator<Item = (&'static str, &'static [&'static str])> {
    grammars().map(|grammar| (grammar.name, grammar.aliases))
}

/// Names for "this block has no syntax", rendered without tokenizing.
pub const PLAIN_LANGUAGES: &[&str] =
    &["text", "plaintext", "txt", "plain", "gitignore", "dockerignore", "yarnrc", "conf", "config"];

/// Whether `lang` names a block that should render without tokenizing.
pub fn is_plain(lang: &str) -> bool {
    PLAIN_LANGUAGES.iter().any(|name| name.eq_ignore_ascii_case(lang))
}

/// The tag of a block highlighted part by part, by the grammars of the
/// languages it mixes; see the `mdx` module.
pub const MDX: &str = "mdx";

/// Whether `lang` names an MDX block.
pub fn is_mdx(lang: &str) -> bool {
    lang.eq_ignore_ascii_case(MDX)
}

/// Every alias this crate answers to, for the caller's capability check.
pub fn supported_languages() -> impl Iterator<Item = &'static str> {
    grammars()
        .flat_map(|grammar| grammar.aliases.iter().copied())
        .chain(PLAIN_LANGUAGES.iter().copied())
        .chain(std::iter::once(MDX))
}
