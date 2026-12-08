use super::rich::SearchCandidate;
use std::cmp::Ordering;

pub(super) fn select_top_k<'a, F>(
    candidates: &mut Vec<(usize, SearchCandidate<'a, F>)>,
    limit: usize,
) {
    if limit == 0 {
        candidates.clear();
        return;
    }
    let compare = |(left_idx, left): &(usize, SearchCandidate<'a, F>),
                   (right_idx, right): &(usize, SearchCandidate<'a, F>)| {
        right
            .score
            .partial_cmp(&left.score)
            .unwrap_or(Ordering::Equal)
            .then_with(|| left_idx.cmp(right_idx))
    };
    // Partition only when most candidates will be discarded. Sorting the
    // retained prefix preserves the score/document-index order exactly.
    // The caller's threshold filter excludes NaNs before selection.
    // Selecting the last retained item also gives limit=1 the standard
    // library's linear minimum scan rather than a general partition.
    if limit < candidates.len() / 2 {
        candidates.select_nth_unstable_by(limit - 1, compare);
        candidates.truncate(limit);
    }
    candidates.sort_by(compare);
    candidates.truncate(limit);
}
