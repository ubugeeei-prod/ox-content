use super::*;
use crate::{SearchDocument, SearchIndexBuilder};

#[test]
fn top_k_matches_complete_ranking_for_limits_ties_filters_and_thresholds() {
    let mut builder = SearchIndexBuilder::new();
    for i in 0..513 {
        builder.add_document(SearchDocument {
            id: format!("{}/{:04}", if i % 3 == 0 { "guide" } else { "api" }, 513 - i),
            title: format!("Render {}", i % 7),
            url: format!("/{i}"),
            body: format!("render pipeline markdown configuration {}", "render ".repeat(i % 9)),
            headings: vec!["Render pipeline".to_string()],
            code: vec!["render_page".to_string()],
        });
    }
    let index = builder.build();
    for query in
        ["render", "render markdown", "rend", "rendre", "@guide render", "\"render pipeline\""]
    {
        for threshold in [0.0, 0.5, f64::INFINITY, f64::NAN] {
            let full_options =
                SearchOptions { limit: usize::MAX, prefix: true, fuzzy: true, threshold };
            let full = index.search(query, &full_options);
            for limit in [0, 1, 3, 10, 127, 256, 257, 512, 513, 514, usize::MAX] {
                let actual = index.search(query, &SearchOptions { limit, ..full_options.clone() });
                assert_eq!(
                    serde_json::to_value(actual).unwrap(),
                    serde_json::to_value(&full[..full.len().min(limit)]).unwrap(),
                    "query={query}, limit={limit}, threshold={threshold}",
                );
            }
        }
    }
}

#[test]
fn non_finite_candidate_scores_are_filtered_before_selection() {
    let mut builder = SearchIndexBuilder::new();
    for i in 0..32 {
        builder.add_simple(&i.to_string(), "render", "/", "render pipeline");
    }
    let mut index = builder.build();
    index.avg_dl = f64::NAN;
    assert!(index.search("render", &SearchOptions::default()).is_empty());
}

#[test]
fn title_only_documents_have_finite_scores() {
    let mut builder = SearchIndexBuilder::new();
    builder.add_simple("title", "Rust", "/", "");
    let index = builder.build();
    let results = index.search("rust", &SearchOptions::default());
    assert_eq!(results.len(), 1);
    assert!(results[0].score.is_finite());
}
