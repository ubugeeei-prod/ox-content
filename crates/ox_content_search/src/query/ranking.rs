use super::rich::SearchCandidate;
use std::cmp::Ordering;

pub(super) fn select_top_k(candidates: &mut Vec<(usize, SearchCandidate)>, limit: usize) {
    let compare = |(left_idx, left): &(usize, SearchCandidate),
                   (right_idx, right): &(usize, SearchCandidate)| {
        right
            .score
            .partial_cmp(&left.score)
            .unwrap_or(Ordering::Equal)
            .then_with(|| left_idx.cmp(right_idx))
    };
    // Partition only when most candidates will be discarded. Sorting the
    // retained prefix preserves the score/document-index order exactly.
    // The caller's threshold filter excludes NaNs before selection.
    if limit < candidates.len() / 2 {
        candidates.select_nth_unstable_by(limit, compare);
        candidates.truncate(limit);
    }
    candidates.sort_by(compare);
    candidates.truncate(limit);
}
