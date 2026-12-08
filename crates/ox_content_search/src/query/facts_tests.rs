use super::*;

#[test]
fn packed_facts_preserve_the_legacy_unique_tuples_and_first_seen_terms() {
    let terms =
        ["", "render", "pipeline", "文書", "İ", "i\u{307}", "code", "scope", "a", "b", "c", "d"];
    let mut events = Vec::new();
    for term in terms {
        for field in FIELDS {
            for kind in KINDS {
                events.push((term, field, kind));
            }
        }
    }
    // Interleave repeated terms and every field/kind, including spills past
    // the four-group vector capacity. This models the old tuple collection.
    events.extend(events.clone().into_iter().rev());
    let mut state = 42u64;
    for _ in 0..512 {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        let index = usize::try_from(state >> 32).unwrap() % events.len();
        events.push(events[index]);
    }
    for count in [0, 1, 2, 15, 16, 17, 31, 32, 63, 128, 193, events.len()] {
        let mut candidate = SearchCandidate::<LegacyFacts<'_>>::default();
        let mut legacy = Vec::new();
        let mut expected_terms = Vec::new();
        for &(term, field, kind) in &events[..count] {
            candidate.add_term_match(term, field, kind);
            if !legacy.contains(&(term, field, kind)) {
                legacy.push((term, field, kind));
            }
            if !expected_terms.contains(&term.to_string()) {
                expected_terms.push(term.to_string());
            }
        }
        let encode =
            |(term, field, kind): (&str, Field, MatchKind)| format!("{term:?}:{field:?}:{kind:?}");
        let mut expected = legacy.iter().copied().map(encode).collect::<Vec<_>>();
        let mut actual = candidate.facts().map(encode).collect::<Vec<_>>();
        expected.sort();
        actual.sort();
        assert_eq!(actual, expected, "prefix length {count}");
        assert_eq!(candidate.fact_count(), legacy.len());
        assert_eq!(candidate.matches(), expected_terms);
    }
}

#[test]
fn single_term_storage_matches_all_legacy_field_kind_combinations() {
    for term in ["", "render", "文書", "i\u{307}"] {
        let mut compact = SearchCandidate::<SingleTermFacts<'_>>::default();
        let mut legacy = SearchCandidate::<LegacyFacts<'_>>::default();
        assert_eq!(compact.fact_count(), 0);
        assert!(compact.matches().is_empty());
        for _ in 0..3 {
            for field in FIELDS {
                for kind in KINDS {
                    compact.add_term_match(term, field, kind);
                    legacy.add_term_match(term, field, kind);
                    assert_eq!(compact.fact_count(), legacy.fact_count());
                    assert_eq!(compact.matches(), legacy.matches());
                    let encode = |(term, field, kind): (&str, Field, MatchKind)| {
                        format!("{term:?}:{field:?}:{kind:?}")
                    };
                    let mut actual = compact.facts().map(encode).collect::<Vec<_>>();
                    let mut expected = legacy.facts().map(encode).collect::<Vec<_>>();
                    actual.sort();
                    expected.sort();
                    assert_eq!(actual, expected);
                }
            }
        }
    }
}
