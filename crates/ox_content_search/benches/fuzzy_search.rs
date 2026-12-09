//! Kernel and complete-query measurements with exact output receipts.

#![allow(clippy::cast_precision_loss, clippy::cast_sign_loss, clippy::print_stdout)]

use std::fs;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ox_content_search::{SearchIndexBuilder, SearchOptions};

// Compile the revision's private production helper without exposing a public
// benchmark-only API. Full search rows below call the library itself.
#[allow(dead_code, unused_imports)]
#[path = "../src/fuzzy.rs"]
mod fuzzy;

fn collect_words(path: &Path, words: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(path) else { return };
    let mut paths: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
    paths.sort();
    for path in paths {
        if path.file_name().is_some_and(|name| name == ".git") {
            continue;
        }
        if path.is_dir() {
            collect_words(&path, words);
        } else if path.extension().is_some_and(|extension| extension == "md") {
            let text = fs::read_to_string(path).expect("UTF-8 corpus");
            words.extend(
                text.split(|ch: char| !ch.is_alphanumeric())
                    .filter(|word| word.chars().count() >= 3)
                    .map(str::to_lowercase),
            );
        }
    }
}

fn measure(mut operation: impl FnMut(), millis: u64) -> f64 {
    operation();
    let mut count = 1u32;
    loop {
        let start = Instant::now();
        for _ in 0..count {
            operation();
        }
        let elapsed = start.elapsed();
        if elapsed >= Duration::from_millis(10) {
            let iterations = ((millis as f64 * 1_000_000.0 / elapsed.as_nanos() as f64)
                * f64::from(count))
            .max(1.0) as u32;
            let start = Instant::now();
            for _ in 0..iterations {
                operation();
            }
            return start.elapsed().as_nanos() as f64 / f64::from(iterations);
        }
        count *= 2;
    }
}

fn main() {
    let root = std::env::var_os("OX_CONTENT_PERF_FIXTURES")
        .map_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."), PathBuf::from);
    let output = std::env::var_os("OX_CONTENT_PERF_OUTPUT").map(PathBuf::from);
    let millis = std::env::var("OX_CONTENT_PERF_MILLIS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(150);
    if let Some(output) = &output {
        fs::create_dir_all(output).expect("output directory");
    }
    let mut corpus = Vec::new();
    collect_words(&root.join("tools/benchmarks/corpus"), &mut corpus);
    collect_words(&root.join("docs/content"), &mut corpus);
    corpus.sort();
    corpus.dedup();
    let identifiers: Vec<_> = (0..10_000).map(|id| format!("configurecomponent{id:05}")).collect();
    println!("fixture\tmode\tbytes\tns");
    for (name, words, queries) in [
        ("identifiers", identifiers, vec!["configurecomponent0012", "configurecomponent00012x"]),
        ("documentation", corpus, vec!["instal", "componnet", "configuratoin", "réactivité"]),
        (
            "unicode",
            vec![
                "日本語文書検索",
                "日本語文章検索",
                "réactivité",
                "reactivity",
                "naïveté",
                "naivete",
            ]
            .into_iter()
            .map(str::to_string)
            .collect(),
            vec!["日本語文章検査", "réactivite", "naivete"],
        ),
    ] {
        let mut builder = SearchIndexBuilder::new();
        for (id, chunk) in words.chunks(128).enumerate() {
            builder.add_simple(&id.to_string(), "Reference", &format!("/{id}"), &chunk.join(" "));
        }
        let index = builder.build();
        let options = SearchOptions { fuzzy: true, prefix: false, ..SearchOptions::default() };
        if let Some(output) = &output {
            let weights: Vec<_> = queries
                .iter()
                .map(|query| {
                    words
                        .iter()
                        .map(|term| fuzzy::fuzzy_match_weight(query, term))
                        .collect::<Vec<_>>()
                })
                .collect();
            fs::write(
                output.join(format!("{name}.weights")),
                serde_json::to_vec(&weights).unwrap(),
            )
            .expect("weight output");
            let results: Vec<_> =
                queries.iter().map(|query| index.search(query, &options)).collect();
            fs::write(
                output.join(format!("{name}.results")),
                serde_json::to_vec(&results).unwrap(),
            )
            .expect("search output");
        }
        let bytes: usize = words.iter().map(String::len).sum();
        for mode in ["distance", "search"] {
            let ns = measure(
                || {
                    for query in &queries {
                        if mode == "distance" {
                            for term in &words {
                                black_box(fuzzy::fuzzy_match_weight(
                                    black_box(query),
                                    black_box(term),
                                ));
                            }
                        } else {
                            black_box(index.search(black_box(query), black_box(&options)));
                        }
                    }
                },
                millis,
            );
            println!("{name}\t{mode}\t{bytes}\t{ns:.3}");
        }
    }
}
