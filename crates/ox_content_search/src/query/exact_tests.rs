use super::*;
use crate::index::SearchIndexBuilder;
use crate::query::{MIN_PREFIX_MATCH_LEN, ranking, rich::phrase_tokens};

#[test]
fn specialized_and_fallback_queries_match_the_general_engine_completely() {
    let mut builder = SearchIndexBuilder::new();
    for i in 0..96 {
        builder.add_document(crate::index::SearchDocument {
            id: format!("{}/{i}", if i % 3 == 0 { "guide" } else { "api" }),
            title: format!("Configuration {i}"),
            url: format!("/en/v1/{i}"),
            body: format!(
                "configuration pipeline {} 文書 café İ naïve",
                "configuration ".repeat(i % 7)
            ),
            headings: vec!["Configuration".into(), "Pipeline".into()],
            code: vec!["CONFIGURATION config_value123".into()],
        });
    }
    let index = builder.build();
    let long = "x".repeat(257);
    for query in [
        "",
        "configuration",
        "CONFIGURATION",
        "config_value123",
        "pipeline",
        "123",
        "a",
        "_",
        "missing",
        "configuration pipeline",
        "\"configuration pipeline\"",
        "configur",
        "configur*",
        "@guide configuration",
        "configuration locale:en",
        "configuration version:v1",
        "文書",
        "café",
        "İ",
        "naïve",
        "configuration\u{2003}pipeline",
        &long,
    ] {
        for prefix in [false, true] {
            for fuzzy in [false, true] {
                for limit in [0, 1, 2, 10, 47, 48, 49, 95, 96, 1000] {
                    for threshold in [f64::NEG_INFINITY, -0.0, 0.01, 1.0, f64::INFINITY, f64::NAN] {
                        let options = SearchOptions { limit, prefix, fuzzy, threshold };
                        let expected =
                            serde_json::to_vec(&index.search_general(query, &options)).unwrap();
                        let actual = serde_json::to_vec(&index.search(query, &options)).unwrap();
                        assert_eq!(actual, expected, "{query:?}, {options:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn ascii_classifier_does_not_accept_query_syntax_or_unicode_boundaries() {
    let mut builder = SearchIndexBuilder::new();
    builder.add_simple("one", "Configuration", "/one", "configuration config_value123");
    let index = builder.build();
    let options = SearchOptions { prefix: false, fuzzy: false, ..SearchOptions::default() };
    for byte in 0u8..=127 {
        let query = format!("config{}uration", char::from(byte));
        assert_eq!(
            serde_json::to_value(index.search(&query, &options)).unwrap(),
            serde_json::to_value(index.search_general(&query, &options)).unwrap(),
            "byte {byte}"
        );
    }
    for length in [255, 256, 257] {
        let query = "x".repeat(length);
        assert_eq!(
            serde_json::to_value(index.search(&query, &options)).unwrap(),
            serde_json::to_value(index.search_general(&query, &options)).unwrap()
        );
    }
}

// Frozen pre-specialization implementation, compiled only as a test oracle.
impl SearchIndex {
    fn search_general(&self, query: &str, options: &SearchOptions) -> Vec<SearchResult> {
        if query.is_empty() || self.is_empty() {
            return Vec::new();
        }

        let parsed_query = parse_search_query(query);
        if parsed_query.is_empty() {
            return Vec::new();
        }
        let constraints = SearchConstraints::from_query(&parsed_query);

        // Calculate scores for each document
        let mut doc_scores: FxHashMap<usize, SearchCandidate> = FxHashMap::default();

        let term_tokens = term_tokens(&parsed_query);
        let phrase_tokens = phrase_tokens(&parsed_query);
        let has_scoring_query = !term_tokens.is_empty()
            || !phrase_tokens.is_empty()
            || !parsed_query.prefixes.is_empty();

        if !has_scoring_query && constraints.has_refinements() {
            for (doc_idx, doc) in self.documents.iter().enumerate() {
                if constraints.matches(doc) {
                    doc_scores.entry(doc_idx).or_default();
                }
            }
        }

        for (i, token) in term_tokens.iter().enumerate() {
            let is_last = i == term_tokens.len() - 1;

            if is_last && options.prefix && token.len() >= MIN_PREFIX_MATCH_LEN {
                // Prefix expansion is limited to the final token so a query
                // like "render mar" can reuse exact postings for "render" and
                // only scan vocabulary terms for the active completion token.
                for term in self.index.keys().filter(|term| term.starts_with(token)) {
                    self.score_matching_term(
                        term,
                        1.0,
                        MatchKind::Prefix,
                        constraints,
                        &mut doc_scores,
                    );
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

        for token in &phrase_tokens {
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
                let ranking = result_ranking(score, candidate, &parsed_query);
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
