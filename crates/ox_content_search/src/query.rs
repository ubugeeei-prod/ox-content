//! Search query engine with BM25 scoring.

mod dispatch;
mod facts;
mod scoring;

use rustc_hash::FxHashMap;

use serde::{Deserialize, Serialize};

use crate::index::SearchIndex;
use crate::scope::SearchQuery;
use facts::FactStore;

mod ranking;
mod rich;
mod snippet;

pub use rich::{SearchResultMetadata, SearchResultRanking};

use rich::{
    MatchKind, SearchCandidate, SearchConstraints, result_aria_label, result_metadata,
    result_ranking,
};

/// Search options.
///
/// Defaults match the client-side search runtime defaults.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchOptions {
    /// Maximum number of results to return.
    ///
    /// Default: `10`.
    #[serde(default = "default_limit")]
    pub limit: usize,

    /// Enable prefix matching for the last token.
    ///
    /// Default: `true`.
    #[serde(default = "default_prefix")]
    pub prefix: bool,

    /// Enable fuzzy matching (edit distance).
    ///
    /// Default: `false`.
    #[serde(default)]
    pub fuzzy: bool,

    /// Minimum score threshold (0.0 - 1.0).
    ///
    /// Default: `0.0`.
    #[serde(default)]
    pub threshold: f64,
}

fn default_limit() -> usize {
    10
}

fn default_prefix() -> bool {
    true
}

impl Default for SearchOptions {
    fn default() -> Self {
        Self { limit: 10, prefix: true, fuzzy: false, threshold: 0.0 }
    }
}

/// A search result with relevance score.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    /// Document ID.
    pub id: String,

    /// Document title.
    pub title: String,

    /// Document URL.
    pub url: String,

    /// Relevance score.
    pub score: f64,

    /// Matched terms.
    pub matches: Vec<String>,

    /// Content snippet with highlights.
    pub snippet: String,

    /// Hierarchical result metadata for richer cards.
    pub metadata: SearchResultMetadata,

    /// Stable explanation of the ranking inputs.
    pub ranking: SearchResultRanking,

    /// Concise accessible label for result cards.
    #[serde(rename = "ariaLabel")]
    pub aria_label: String,
}

/// BM25 parameters.
const K1: f64 = 1.2;
const B: f64 = 0.75;
const MIN_PREFIX_MATCH_LEN: usize = 2;
const SNIPPET_MAX_CHARS: usize = 150;

impl SearchIndex {
    fn search_with<'a, F: FactStore<'a>, I: Iterator<Item = &'a str>>(
        &'a self,
        parsed_query: &'a SearchQuery,
        term_tokens: &'a [String],
        phrase_tokens: &'a [String],
        options: &SearchOptions,
        mut prepared_prefixes: Option<([Option<&'a str>; 2], I)>,
    ) -> Vec<SearchResult> {
        let constraints = SearchConstraints::from_query(parsed_query);

        // Calculate scores for each document. Borrowed facts drop before tokens.
        let mut doc_scores: FxHashMap<usize, SearchCandidate<'a, F>> = FxHashMap::default();

        let has_scoring_query = !term_tokens.is_empty()
            || !phrase_tokens.is_empty()
            || !parsed_query.prefixes.is_empty();

        if !has_scoring_query && constraints.has_refinements() {
            for (doc_idx, doc) in self.documents.iter().enumerate() {
                if constraints.matches(doc) {
                    doc_scores.entry(doc_idx).or_insert_with(SearchCandidate::new);
                }
            }
        }

        for (i, token) in term_tokens.iter().enumerate() {
            let is_last = i == term_tokens.len() - 1;

            if is_last && options.prefix && token.len() >= MIN_PREFIX_MATCH_LEN {
                // Prefix expansion is limited to the final token so a query
                // like "render mar" can reuse exact postings for "render" and
                // only scan vocabulary terms for the active completion token.
                if let Some((first, rest)) = prepared_prefixes.take() {
                    for term in first.into_iter().flatten() {
                        self.score_matching_term(
                            term,
                            1.0,
                            MatchKind::Prefix,
                            constraints,
                            &mut doc_scores,
                        );
                    }
                    for term in rest {
                        self.score_matching_term(
                            term,
                            1.0,
                            MatchKind::Prefix,
                            constraints,
                            &mut doc_scores,
                        );
                    }
                } else {
                    for term in self.index.keys().filter(|term| term.starts_with(token)) {
                        self.score_matching_term(
                            term,
                            1.0,
                            MatchKind::Prefix,
                            constraints,
                            &mut doc_scores,
                        );
                    }
                }
            } else {
                self.score_matching_term(token, 1.0, MatchKind::Term, constraints, &mut doc_scores);
            }

            if options.fuzzy {
                for (term, weight) in self.fuzzy_terms(token, is_last && options.prefix) {
                    self.score_matching_term(
                        term,
                        weight,
                        MatchKind::Fuzzy,
                        constraints,
                        &mut doc_scores,
                    );
                }
            }
        }

        for token in phrase_tokens {
            self.score_matching_term(token, 1.0, MatchKind::Term, constraints, &mut doc_scores);
            if options.fuzzy {
                for (term, weight) in self.fuzzy_terms(token, false) {
                    self.score_matching_term(
                        term,
                        weight,
                        MatchKind::Fuzzy,
                        constraints,
                        &mut doc_scores,
                    );
                }
            }
        }

        for prefix in &parsed_query.prefixes {
            if prefix.len() >= MIN_PREFIX_MATCH_LEN {
                for term in self.index.keys().filter(|term| term.starts_with(prefix)) {
                    self.score_matching_term(
                        term,
                        1.0,
                        MatchKind::Prefix,
                        constraints,
                        &mut doc_scores,
                    );
                }
            }
        }

        for phrase in &parsed_query.phrases {
            self.score_matching_phrase(phrase, constraints, &mut doc_scores);
        }

        // Sort and limit candidates before constructing result payloads.
        // Snippet generation scans and lowercases document bodies, so doing it
        // only for returned results avoids wasted work on documents that lose
        // the ranking step.
        let mut ranked_docs: Vec<_> = doc_scores
            .into_iter()
            .filter(|(_, candidate)| candidate.score >= options.threshold)
            .collect();

        ranking::select_top_k(&mut ranked_docs, options.limit);

        ranked_docs
            .into_iter()
            .map(|(doc_idx, candidate)| {
                let doc = &self.documents[doc_idx];
                let score = candidate.score;
                let matches = candidate.matches();
                let snippet = self.generate_snippet(&doc.body, &matches, SNIPPET_MAX_CHARS);
                let metadata =
                    result_metadata(doc, &matches, constraints, parsed_query.filters.clone());
                let ranking = result_ranking(score, candidate, parsed_query);
                let aria_label = result_aria_label(doc, &metadata, &ranking);
                SearchResult {
                    id: doc.id.clone(),
                    title: doc.title.clone(),
                    url: doc.url.clone(),
                    score,
                    matches,
                    snippet,
                    metadata,
                    ranking,
                    aria_label,
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "query/ranking_tests.rs"]
mod ranking_tests;
