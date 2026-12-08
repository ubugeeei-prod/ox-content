use super::facts::{LegacyFacts, SingleTermFacts};
use super::rich::{phrase_tokens, term_tokens};
use super::{MIN_PREFIX_MATCH_LEN, SearchOptions, SearchResult};
use crate::index::SearchIndex;
use crate::scope::parse_search_query;

impl SearchIndex {
    /// Searches the index with the given query.
    #[must_use]
    pub fn search(&self, query: &str, options: &SearchOptions) -> Vec<SearchResult> {
        if query.is_empty() || self.is_empty() {
            return Vec::new();
        }
        let parsed = parse_search_query(query);
        if parsed.is_empty() {
            return Vec::new();
        }
        let terms = term_tokens(&parsed);
        let phrases = phrase_tokens(&parsed);
        if terms.len() == 1 && phrases.is_empty() && parsed.prefixes.is_empty() && !options.fuzzy {
            if options.prefix && terms[0].len() >= MIN_PREFIX_MATCH_LEN {
                // Resolve once, preserving vocabulary iteration order. Reuse the
                // same plan for either storage type instead of rescanning or allocating a term list.
                let mut prefixes = self
                    .index
                    .keys()
                    .filter(|term| term.starts_with(&terms[0]))
                    .map(String::as_str);
                let first = prefixes.next();
                let second = prefixes.next();
                if let (Some(term), None) = (first, second) {
                    return self.search_with::<SingleTermFacts<'_>, _>(
                        &parsed,
                        &terms,
                        &phrases,
                        options,
                        Some(([Some(term), None], std::iter::empty())),
                    );
                }
                return self.search_with::<LegacyFacts<'_>, _>(
                    &parsed,
                    &terms,
                    &phrases,
                    options,
                    Some(([first, second], prefixes)),
                );
            }
            return self.search_with::<SingleTermFacts<'_>, std::iter::Empty<&str>>(
                &parsed, &terms, &phrases, options, None,
            );
        }
        self.search_with::<LegacyFacts<'_>, std::iter::Empty<&str>>(
            &parsed, &terms, &phrases, options, None,
        )
    }
}
