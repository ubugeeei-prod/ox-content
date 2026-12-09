//! Tokenization and complete index construction with exact output receipts.
#![allow(clippy::cast_precision_loss, clippy::print_stdout)]
use ox_content_search::{SearchDocument, SearchIndexBuilder};
use std::fs;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[allow(dead_code, unused_imports)]
#[path = "../src/tokenizer.rs"]
mod tokenizer;

fn ascii_documents(dir: &Path, out: &mut String) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
    paths.sort();
    for path in paths {
        if out.len() >= 256 * 1024 {
            break;
        }
        if path.is_dir() {
            ascii_documents(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "md") {
            let text = fs::read_to_string(path).unwrap();
            if text.is_ascii() {
                out.push_str(&text);
                out.push('\n');
            }
        }
    }
}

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

fn build(documents: &[SearchDocument]) -> ox_content_search::SearchIndex {
    let mut builder = SearchIndexBuilder::new();
    for document in documents {
        builder.add_document(document.clone());
    }
    builder.build()
}

fn main() {
    let root = std::env::var_os("OX_CONTENT_PERF_FIXTURES")
        .map_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."), PathBuf::from);
    let output = std::env::var_os("OX_CONTENT_PERF_OUTPUT").map(PathBuf::from);
    if let Some(output) = &output {
        fs::create_dir_all(output).unwrap();
    }
    let millis =
        std::env::var("OX_CONTENT_PERF_MILLIS").ok().and_then(|v| v.parse().ok()).unwrap_or(150);
    let mut ascii = String::new();
    ascii_documents(&root.join("docs/content"), &mut ascii);
    assert!(!ascii.is_empty(), "ASCII documentation is required");
    let identifiers =
        (0..2_000).map(|i| format!("ConfigureComponent_{i:05}")).collect::<Vec<_>>().join(" ");
    let unicode = "日本語の文書検索。ひらがな カタカナ 한글 café naïveté Straße İ e\u{301} 😀\n"
        .repeat(1_024);
    let mixed = format!("{ascii}日本語");
    println!("fixture\tmode\tbytes\tns");
    for (name, text) in [
        ("ascii-docs", ascii),
        ("identifiers", identifiers),
        ("unicode", unicode),
        ("mixed-tail", mixed),
    ] {
        let lines: Vec<_> = text.lines().collect();
        let documents: Vec<_> = lines
            .chunks(8)
            .enumerate()
            .map(|(i, chunk)| SearchDocument {
                id: i.to_string(),
                title: "Reference".to_string(),
                url: format!("/{i}"),
                body: chunk.join("\n"),
                headings: Vec::new(),
                code: Vec::new(),
            })
            .collect();
        if let Some(output) = &output {
            fs::write(
                output.join(format!("{name}-tokens.json")),
                serde_json::to_vec(&(tokenizer::tokenize(&text), tokenizer::tokenize_query(&text)))
                    .unwrap(),
            )
            .unwrap();
            fs::write(output.join(format!("{name}-index.json")), build(&documents).to_json())
                .unwrap();
        }
        for mode in ["index-tokens", "query-tokens", "build-index"] {
            let ns = measure(
                || match mode {
                    "index-tokens" => {
                        black_box(tokenizer::tokenize(black_box(&text)));
                    }
                    "query-tokens" => {
                        black_box(tokenizer::tokenize_query(black_box(&text)));
                    }
                    _ => {
                        black_box(build(black_box(&documents)));
                    }
                },
                millis,
            );
            println!("{name}\t{mode}\t{}\t{ns:.3}", text.len());
        }
    }
}
