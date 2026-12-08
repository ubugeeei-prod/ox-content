use ox_content_search::{SearchIndexBuilder, SearchOptions};

#[test]
fn overlapping_term_prefix_and_phrase_keep_match_order_and_explanations() {
    let mut builder = SearchIndexBuilder::new();
    builder.add_simple(
        "guide/configuration",
        "Configuration Pipeline",
        "/guide/configuration",
        "configuration pipeline configuration",
    );
    let index = builder.build();
    let results = index.search(
        "\"configuration pipeline\" configur* configuration",
        &SearchOptions { fuzzy: true, ..SearchOptions::default() },
    );
    assert_eq!(results.len(), 1);
    let result = &results[0];
    assert_eq!(result.matches, ["configuration", "pipeline", "configuration pipeline"]);
    assert_eq!(result.ranking.fields, ["title", "body"]);
    assert_eq!(
        result.ranking.reasons,
        [
            "body phrase match: configuration pipeline",
            "title phrase match: configuration pipeline",
            "title prefix match: configuration",
            "title term match: configuration",
            "title term match: pipeline",
        ]
    );
    assert_eq!(result.aria_label, "Configuration Pipeline, 5 ranking reasons");
}
