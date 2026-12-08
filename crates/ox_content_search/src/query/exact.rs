//! Narrow single-term specialization; the general engine keeps its prior layout.
use super::rich::{
    MatchKind, SearchCandidate, SearchConstraints, result_aria_label, result_metadata,
    result_ranking, term_tokens,
};
use super::{B, K1, SNIPPET_MAX_CHARS, SearchOptions, SearchResult};
use crate::index::{Field, SearchIndex};
use crate::scope::parse_search_query;
use rustc_hash::FxHashMap;
use std::cmp::Ordering;

#[derive(Default)]
struct ExactCandidate {
    score: f64,
    fields: u8,
}

const FIELDS: [Field; 4] = [Field::Title, Field::Heading, Field::Body, Field::Code];

impl SearchIndex {
    /// Searches the index with the given query.
    #[must_use]
    pub fn search(&self, query: &str, options: &SearchOptions) -> Vec<SearchResult> {
        if query.is_empty() || self.is_empty() {
            return Vec::new();
        }
        // No expansion, syntax, Unicode or unbounded eligibility scan here.
        // Those queries use the unchanged general engine and candidate type.
        if options.fuzzy
            || options.prefix
            || query.len() > 256
            || !query.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        {
            return self.search_general(query, options);
        }
        self.search_exact(query, options)
    }

    fn search_exact(&self, query: &str, options: &SearchOptions) -> Vec<SearchResult> {
        let parsed = parse_search_query(query);
        let terms = term_tokens(&parsed);
        let [term] = terms.as_slice() else {
            return self.search_general(query, options);
        };
        let Some(postings) = self.index.get(term) else {
            return Vec::new();
        };
        let idf = self.compute_idf(self.df.get(term).copied().unwrap_or(1));
        let mut scores: FxHashMap<usize, ExactCandidate> = FxHashMap::default();
        for posting in postings {
            #[allow(clippy::cast_precision_loss)]
            let doc_len = self.documents[posting.doc_idx].body.len() as f64;
            let tf = f64::from(posting.tf);
            // Keep precisely the general engine's arithmetic and posting order.
            let score = idf
                * ((tf * (K1 + 1.0)) / K1.mul_add(1.0 - B + B * doc_len / self.avg_dl, tf))
                * posting.field.boost()
                * 1.0;
            let entry = scores.entry(posting.doc_idx).or_default();
            entry.score += score;
            entry.fields |= field_bit(posting.field);
        }
        let mut ranked: Vec<_> = scores
            .into_iter()
            .filter(|(_, candidate)| candidate.score >= options.threshold)
            .collect();
        select_exact_top_k(&mut ranked, options.limit);
        let constraints = SearchConstraints::from_query(&parsed);
        ranked
            .into_iter()
            .map(|(doc_idx, compact)| {
                let doc = &self.documents[doc_idx];
                // Reuse the established formatter for winners only. Its score
                // field is not used by result_ranking, which takes the score explicitly.
                let mut candidate = SearchCandidate::default();
                for field in FIELDS {
                    if compact.fields & field_bit(field) != 0 {
                        candidate.add_term_match(term, field, MatchKind::Term);
                    }
                }
                let matches = candidate.matches();
                let snippet = self.generate_snippet(&doc.body, &matches, SNIPPET_MAX_CHARS);
                let metadata = result_metadata(doc, &matches, constraints, parsed.filters.clone());
                let ranking = result_ranking(compact.score, candidate, &parsed);
                let aria_label = result_aria_label(doc, &metadata, &ranking);
                SearchResult {
                    id: doc.id.clone(),
                    title: doc.title.clone(),
                    url: doc.url.clone(),
                    score: compact.score,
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

fn field_bit(field: Field) -> u8 {
    1 << match field {
        Field::Title => 0,
        Field::Heading => 1,
        Field::Body => 2,
        Field::Code => 3,
    }
}

// Keep the general engine's selection function monomorphic and unchanged.
// The same total ordering and crossover apply to this smaller candidate.
fn select_exact_top_k(candidates: &mut Vec<(usize, ExactCandidate)>, limit: usize) {
    if limit == 0 {
        candidates.clear();
        return;
    }
    let compare = |(left_idx, left): &(usize, ExactCandidate),
                   (right_idx, right): &(usize, ExactCandidate)| {
        right
            .score
            .partial_cmp(&left.score)
            .unwrap_or(Ordering::Equal)
            .then_with(|| left_idx.cmp(right_idx))
    };
    if limit < candidates.len() / 2 {
        candidates.select_nth_unstable_by(limit - 1, compare);
        candidates.truncate(limit);
    }
    candidates.sort_by(compare);
    candidates.truncate(limit);
}

#[cfg(test)]
#[path = "exact_tests.rs"]
mod tests;
