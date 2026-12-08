use super::*;
use crate::index::SearchIndexBuilder;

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
                        let options = SearchOptions { prefix, fuzzy, limit, threshold };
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
    let options = SearchOptions { fuzzy: false, prefix: false, ..SearchOptions::default() };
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
