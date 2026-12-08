use super::{
    B, K1,
    facts::FactStore,
    rich::{MatchKind, PHRASE_MATCH_BOOST, SearchCandidate, SearchConstraints, phrase_fields},
    snippet,
};
use crate::fuzzy::fuzzy_match_weight;
use crate::index::SearchIndex;
use rustc_hash::FxHashMap;

impl SearchIndex {
    /// Computes IDF (Inverse Document Frequency).
    #[allow(clippy::cast_precision_loss)]
    fn compute_idf(&self, df: usize) -> f64 {
        let n = self.doc_count as f64;
        let df = df as f64;
        ((n - df + 0.5) / (df + 0.5)).ln_1p()
    }

    pub(super) fn score_matching_term<'a, F: FactStore<'a>>(
        &self,
        term: &'a str,
        weight: f64,
        kind: MatchKind,
        constraints: SearchConstraints<'_>,
        doc_scores: &mut FxHashMap<usize, SearchCandidate<'a, F>>,
    ) {
        let Some(postings) = self.index.get(term) else {
            return;
        };

        let df = self.df.get(term).copied().unwrap_or(1);
        let idf = self.compute_idf(df);

        for posting in postings {
            let doc = &self.documents[posting.doc_idx];
            if !constraints.matches(doc) {
                continue;
            }

            #[allow(clippy::cast_precision_loss)]
            let doc_len = doc.body.len() as f64;
            let tf = f64::from(posting.tf);

            // BM25 score with field boost
            let score = idf
                * ((tf * (K1 + 1.0)) / K1.mul_add(1.0 - B + B * doc_len / self.avg_dl, tf))
                * posting.field.boost()
                * weight;

            // Accumulate in one per-document entry without intermediate result
            // rows. The query chooses either inline single-term facts or the
            // existing tuple vector; both deduplicate explanations separately
            // from score accumulation.
            let entry = doc_scores.entry(posting.doc_idx).or_insert_with(SearchCandidate::new);
            entry.score += score;
            entry.add_term_match(term, posting.field, kind);
        }
    }

    pub(super) fn score_matching_phrase<'a, F: FactStore<'a>>(
        &self,
        phrase: &'a str,
        constraints: SearchConstraints<'_>,
        doc_scores: &mut FxHashMap<usize, SearchCandidate<'a, F>>,
    ) {
        for (doc_idx, doc) in self.documents.iter().enumerate() {
            if !constraints.matches(doc) {
                continue;
            }

            let fields = phrase_fields(doc, phrase);
            if fields.is_empty() {
                continue;
            }

            let entry = doc_scores.entry(doc_idx).or_insert_with(SearchCandidate::new);
            for field in fields {
                entry.score = field.boost().mul_add(PHRASE_MATCH_BOOST, entry.score);
                entry.add_phrase_match(phrase, field);
            }
        }
    }

    pub(super) fn fuzzy_terms<'a>(
        &'a self,
        token: &'a str,
        skip_prefix_matches: bool,
    ) -> impl Iterator<Item = (&'a str, f64)> {
        self.index.keys().filter_map(move |term| {
            if term == token || (skip_prefix_matches && term.starts_with(token)) {
                return None;
            }
            fuzzy_match_weight(token, term).map(|weight| (term.as_str(), weight))
        })
    }

    /// Generates a snippet of text around matched terms.
    #[allow(clippy::unused_self)]
    pub(super) fn generate_snippet(
        &self,
        body: &str,
        matches: &[String],
        max_len: usize,
    ) -> String {
        snippet::generate_snippet(body, matches, max_len)
    }
}
