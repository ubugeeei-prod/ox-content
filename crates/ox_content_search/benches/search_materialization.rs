//! Complete top-k queries over scaled indexes, with exact output receipts.
#![allow(clippy::cast_precision_loss, clippy::print_stdout)]
use ox_content_search::{SearchDocument, SearchIndexBuilder, SearchOptions};
use std::fs;
use std::hint::black_box;
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn measure(mut operation: impl FnMut(), millis: u64) -> f64 {
    assert!(millis > 0, "OX_CONTENT_PERF_MILLIS must be positive");
    operation();
    let start = Instant::now();
    let mut iterations = 0u32;
    while start.elapsed() < Duration::from_millis(millis) {
        operation();
        iterations += 1;
    }
    let elapsed = start.elapsed();
    assert!(iterations > 0, "measurement interval had no iterations");
    elapsed.as_nanos() as f64 / f64::from(iterations)
}

fn main() {
    let root = std::env::var_os("OX_CONTENT_PERF_FIXTURES")
        .map_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."), PathBuf::from);
    let text = fs::read_to_string(root.join("docs/content/getting-started.md")).unwrap();
    let seed: String = text.chars().take(120).collect();
    let output = std::env::var_os("OX_CONTENT_PERF_OUTPUT").map(PathBuf::from);
    if let Some(output) = &output {
        fs::create_dir_all(output).unwrap();
    }
    let millis =
        std::env::var("OX_CONTENT_PERF_MILLIS").ok().and_then(|v| v.parse().ok()).unwrap_or(150);
    println!("fixture\tmode\tbytes\tns");
    for count in [32, 1_000, 50_000] {
        let mut builder = SearchIndexBuilder::new();
        let mut bytes = 0usize;
        for i in 0..count {
            let body =
                format!("{seed} configuration pipeline {} rareword{i:05}", "render ".repeat(i % 7));
            bytes += body.len();
            builder.add_document(SearchDocument {
                id: format!("{}/{i}", if i % 4 == 0 { "guide" } else { "api" }),
                title: format!("Reference {}", i % 11),
                url: format!("/{i}"),
                body,
                headings: vec!["Configuration".to_string()],
                code: Vec::new(),
            });
        }
        let index = builder.build();
        if let Some(output) = &output {
            for (name, query, prefix, fuzzy) in [
                ("prefix", "configur", true, false),
                ("fuzzy", "configuratoin", false, true),
                ("both", "configur", true, true),
                ("overlap", "\"configuration pipeline\" configuration", false, true),
                ("phrase-prefix", "\"configuration pipeline\" configur", true, false),
                ("scoped-fuzzy", "@guide configuratoin", false, true),
                ("repeated", "configuration configuration pipeline", true, true),
            ] {
                let options =
                    SearchOptions { limit: 10, prefix, fuzzy, ..SearchOptions::default() };
                let results = index.search(query, &options);
                assert!(!results.is_empty(), "positive parity fixture: {name}");
                fs::write(
                    output.join(format!("rank-{count}-parity-{name}.json")),
                    serde_json::to_vec(&results).unwrap(),
                )
                .unwrap();
            }
        }
        for (name, query, prefix, fuzzy) in [
            ("exact", "configuration", false, false),
            ("multi", "configuration pipeline", false, false),
            ("scoped", "@guide configuration", false, false),
            ("narrow", "rareword00001", false, false),
            ("phrase", "\"configuration pipeline\"", false, false),
            ("prefix", "configur", true, false),
            ("wide-prefix", "re", true, false),
            ("vocabulary-prefix", "rareword", true, false),
            ("fuzzy", "configuratoin", false, true),
        ] {
            for limit in [1, 10, 100] {
                let options = SearchOptions { limit, prefix, fuzzy, ..SearchOptions::default() };
                if let Some(output) = &output {
                    fs::write(
                        output.join(format!("rank-{count}-{name}-{limit}.json")),
                        serde_json::to_vec(&index.search(query, &options)).unwrap(),
                    )
                    .unwrap();
                }
                let ns = measure(
                    || {
                        black_box(index.search(black_box(query), black_box(&options)));
                    },
                    millis,
                );
                println!("rank-{count}\t{name}-k{limit}\t{bytes}\t{ns:.3}");
            }
        }
    }
}
