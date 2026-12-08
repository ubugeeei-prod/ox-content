//! Bounded edit-distance helpers for optional search typo tolerance.

const MIN_FUZZY_CHARS: usize = 3;
const LONG_TOKEN_CHARS: usize = 6;
const ONE_EDIT_WEIGHT: f64 = 0.65;
const TWO_EDIT_WEIGHT: f64 = 0.40;

/// Returns a BM25 multiplier for a fuzzy term match.
///
/// The helper returns `None` for exact matches so callers can keep exact and
/// prefix scoring dominant. Distance work is bounded and exits as soon as a row
/// can no longer fit under the threshold.
pub fn fuzzy_match_weight(query: &str, candidate: &str) -> Option<f64> {
    if query.is_ascii() && candidate.is_ascii() {
        return match_weight(query.as_bytes(), candidate.as_bytes());
    }
    // UTF-8 byte distance is not character distance. Keep scalar-value
    // semantics for accents, emoji and mixed-script tokens.
    let query_chars: Vec<char> = query.chars().collect();
    let candidate_chars: Vec<char> = candidate.chars().collect();
    match_weight(&query_chars, &candidate_chars)
}

fn match_weight<T: Eq>(query_chars: &[T], candidate_chars: &[T]) -> Option<f64> {
    let max_len = query_chars.len().max(candidate_chars.len());

    if max_len < MIN_FUZZY_CHARS {
        return None;
    }

    let max_distance = if max_len >= LONG_TOKEN_CHARS { 2 } else { 1 };
    if query_chars.len().abs_diff(candidate_chars.len()) > max_distance {
        return None;
    }

    let distance = bounded_edit_distance(query_chars, candidate_chars, max_distance)?;
    match distance {
        1 => Some(ONE_EDIT_WEIGHT),
        2 => Some(TWO_EDIT_WEIGHT),
        _ => None,
    }
}

/// Only cells within `max_distance` of the diagonal can be accepted.
/// The production thresholds are one or two, so five active cells and
/// two sentinel cells replace both heap-allocated full-width DP rows.
fn bounded_edit_distance<T: Eq>(
    mut left: &[T],
    mut right: &[T],
    max_distance: usize,
) -> Option<usize> {
    debug_assert!(max_distance <= 2);
    if left.len().abs_diff(right.len()) > max_distance {
        return None;
    }
    // Equal affixes never change Levenshtein distance. In API identifiers
    // they often account for nearly the entire token.
    let prefix = left.iter().zip(right).take_while(|(a, b)| a == b).count();
    left = &left[prefix..];
    right = &right[prefix..];
    let suffix = left.iter().rev().zip(right.iter().rev()).take_while(|(a, b)| a == b).count();
    left = &left[..left.len() - suffix];
    right = &right[..right.len() - suffix];
    if left.is_empty() || right.is_empty() {
        let distance = left.len().max(right.len());
        return (distance <= max_distance).then_some(distance);
    }

    let outside = max_distance + 1;
    let center = max_distance + 1;
    let mut previous = [outside; 7];
    for column in 0..=right.len().min(max_distance) {
        previous[center + column] = column;
    }
    for row in 1..=left.len() {
        let mut current = [outside; 7];
        let mut row_min = outside;
        for column in row.saturating_sub(max_distance)..=right.len().min(row + max_distance) {
            // Column - row is in [-max_distance, max_distance]. Index 0
            // and the cell after the band are untouched sentinels.
            let at = column + center - row;
            let value = if column == 0 {
                row
            } else {
                (previous[at + 1] + 1)
                    .min(current[at - 1] + 1)
                    .min(previous[at] + usize::from(left[row - 1] != right[column - 1]))
            };
            current[at] = value;
            row_min = row_min.min(value);
        }
        if row_min > max_distance {
            return None;
        }
        previous = current;
    }
    let distance = previous[right.len() + center - left.len()];
    (distance <= max_distance).then_some(distance)
}

#[cfg(test)]
#[path = "fuzzy/tests.rs"]
mod differential;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_matches_do_not_receive_fuzzy_weight() {
        assert_eq!(fuzzy_match_weight("install", "install"), None);
    }

    #[test]
    fn short_tokens_stay_precise() {
        assert_eq!(fuzzy_match_weight("go", "do"), None);
    }

    #[test]
    fn one_edit_typo_gets_stronger_weight() {
        assert_eq!(fuzzy_match_weight("instal", "install"), Some(ONE_EDIT_WEIGHT));
    }

    #[test]
    fn long_two_edit_typo_gets_weaker_weight() {
        assert_eq!(fuzzy_match_weight("serach", "search"), Some(TWO_EDIT_WEIGHT));
    }

    #[test]
    fn distant_terms_do_not_match() {
        assert_eq!(fuzzy_match_weight("search", "render"), None);
    }
}
