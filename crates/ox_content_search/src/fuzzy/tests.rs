use super::{TWO_EDIT_WEIGHT, bounded_edit_distance, fuzzy_match_weight};

/// Full Wagner-Fischer matrix: deliberately independent of band offsets,
/// prefix/suffix trimming, early exits, and fixed-width scratch storage.
fn reference(left: &[char], right: &[char]) -> usize {
    let mut matrix = vec![vec![0; right.len() + 1]; left.len() + 1];
    for (row, cells) in matrix.iter_mut().enumerate() {
        cells[0] = row;
    }
    for (column, cell) in matrix[0].iter_mut().enumerate() {
        *cell = column;
    }
    for row in 1..=left.len() {
        for column in 1..=right.len() {
            matrix[row][column] = (matrix[row - 1][column] + 1)
                .min(matrix[row][column - 1] + 1)
                .min(matrix[row - 1][column - 1] + usize::from(left[row - 1] != right[column - 1]));
        }
    }
    matrix[left.len()][right.len()]
}

fn all_words(alphabet: &[char], max_len: usize) -> Vec<Vec<char>> {
    let mut words = vec![Vec::new()];
    let mut start = 0;
    for _ in 0..max_len {
        let end = words.len();
        for index in start..end {
            for &ch in alphabet {
                let mut next = words[index].clone();
                next.push(ch);
                words.push(next);
            }
        }
        start = end;
    }
    words
}

#[test]
fn band_matches_full_matrix_exhaustively() {
    for alphabet in [&['a', 'b'][..], &['é', '日'][..]] {
        let words = all_words(alphabet, 6);
        for left in &words {
            for right in &words {
                let distance = reference(left, right);
                for bound in 0..=2 {
                    assert_eq!(
                        bounded_edit_distance(left, right, bound),
                        (distance <= bound).then_some(distance),
                        "{left:?} -> {right:?} bound {bound}"
                    );
                }
                let expected = if left.len().max(right.len()) < 3 {
                    None
                } else {
                    let bound = if left.len().max(right.len()) >= 6 { 2 } else { 1 };
                    match distance {
                        1 => Some(0.65),
                        2 if bound == 2 => Some(TWO_EDIT_WEIGHT),
                        _ => None,
                    }
                };
                assert_eq!(
                    fuzzy_match_weight(
                        &left.iter().collect::<String>(),
                        &right.iter().collect::<String>()
                    ),
                    expected
                );
            }
        }
    }
}

#[test]
fn long_affixes_and_unicode_keep_scalar_value_distance() {
    for (left, right) in [
        ("configuration", "configuraton"),
        ("prefixabcdefghsuffix", "prefixabxyefghsuffix"),
        ("prefixabcdefghsuffix", "prefixaxycdefghsuffix"),
        ("naïve", "naive"),
        ("日本語文書検索", "日本語文章検索"),
        ("abc😀def", "abc🦀def"),
        ("éééééé", "eeeeee"),
        ("e\u{301}abc", "éabc"),
    ] {
        let a: Vec<char> = left.chars().collect();
        let b: Vec<char> = right.chars().collect();
        let distance = reference(&a, &b);
        for bound in 0..=2 {
            assert_eq!(
                bounded_edit_distance(&a, &b, bound),
                (distance <= bound).then_some(distance)
            );
            assert_eq!(
                bounded_edit_distance(&b, &a, bound),
                (distance <= bound).then_some(distance)
            );
        }
    }
}
