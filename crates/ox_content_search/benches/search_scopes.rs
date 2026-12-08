//! Complete scoped queries; ASCII paths and Unicode fallback are separate fixtures.
#![allow(clippy::cast_precision_loss, clippy::print_stdout)]
use ox_content_search::{SearchIndexBuilder, SearchOptions};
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
    let output = std::env::var_os("OX_CONTENT_PERF_OUTPUT").map(PathBuf::from);
    if let Some(output) = &output {
        fs::create_dir_all(output).unwrap();
    }
    let millis =
        std::env::var("OX_CONTENT_PERF_MILLIS").ok().and_then(|v| v.parse().ok()).unwrap_or(150);
    println!("fixture\tmode\tbytes\tns");
    for (fixture, first, second) in
        [("ascii-scopes", "GUIDE", "API"), ("unicode-scopes", "東京", "大阪")]
    {
        for count in [1_000, 50_000] {
            let mut builder = SearchIndexBuilder::new();
            let mut bytes = 0usize;
            for i in 0..count {
                let id = format!("///{}//{i}///", if i % 4 == 0 { first } else { second });
                let body =
                    format!("configuration pipeline {} rareword{i:05}", "render ".repeat(i % 7));
                bytes += id.len() + body.len();
                builder.add_simple(&id, "Reference", &format!("/{i}"), &body);
            }
            let index = builder.build();
            for (name, query) in [
                ("scoped", format!("@{first} configuration")),
                ("multi-scopes", format!("@{first} @{second} configuration")),
                ("filter-only", format!("@{first}")),
                ("unscoped-control", "configuration".to_string()),
            ] {
                for limit in [1, 10, 100] {
                    let options =
                        SearchOptions { limit, prefix: false, ..SearchOptions::default() };
                    if let Some(output) = &output {
                        fs::write(
                            output.join(format!("{fixture}-{count}-{name}-{limit}.json")),
                            serde_json::to_vec(&index.search(&query, &options)).unwrap(),
                        )
                        .unwrap();
                    }
                    let ns = measure(
                        || {
                            black_box(index.search(black_box(&query), black_box(&options)));
                        },
                        millis,
                    );
                    println!("{fixture}-{count}\t{name}-k{limit}\t{bytes}\t{ns:.3}");
                }
            }
        }
    }
}
