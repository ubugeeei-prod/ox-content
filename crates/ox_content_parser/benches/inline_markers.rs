//! Paired base/head driver for parser tuning; emits one TSV row per workload.
//! The workflow runs the same driver and fixtures against both revisions.

#![allow(clippy::cast_precision_loss, clippy::cast_sign_loss, clippy::print_stdout)]

use std::fmt::Write as _;
use std::fs;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ox_content_allocator::Allocator;
use ox_content_parser::{Parser, ParserOptions};
use ox_content_renderer::HtmlRenderer;

struct Fixture {
    name: String,
    source: String,
    options: ParserOptions,
}

fn fixtures(root: &Path) -> Vec<Fixture> {
    let mut fixtures = Vec::new();
    for (name, text) in [
        ("plain", "Ordinary prose without inline markup. 日本語の文章も保持します。\n"),
        ("emphasis", "A **bold** word, an *italic* word and ~~removed~~ text.\n"),
        ("code_links", "Use [`parse()`](https://example.com/a_b) with `a & b` and **care**.\n"),
        ("entities", "A &amp; B &lt; C and &#123; braces with \\*literal\\* markers.\n"),
        ("unicode", "日本語の **強調** と `コード`、[リンク](https://example.com) です。\n"),
        ("long_prose", "The prose between markers is deliberately long. "),
    ] {
        fixtures.push(Fixture {
            name: name.to_string(),
            source: if name == "long_prose" {
                format!("{}**end**\n\n", text.repeat(100)).repeat(20)
            } else {
                format!("{}\n", text.repeat(8)).repeat(100)
            },
            options: ParserOptions::gfm(),
        });
    }
    for relative in ["README.md", "docs/content/getting-started.md", "CHANGELOG.md"] {
        fixtures.push(Fixture {
            name: relative.replace(['/', '.'], "_"),
            source: fs::read_to_string(root.join(relative)).expect("benchmark fixture"),
            options: ParserOptions::gfm(),
        });
    }
    let corpus = root.join("tools/benchmarks/corpus");
    for project in ["vue-docs", "vite-docs", "rust-book", "typescript-handbook"] {
        let mut source = String::new();
        collect_markdown(&corpus.join(project), &mut source);
        if !source.is_empty() {
            fixtures.push(Fixture {
                name: project.to_string(),
                source,
                options: ParserOptions::gfm(),
            });
        }
    }
    fixtures
}

fn collect_markdown(path: &Path, source: &mut String) {
    let Ok(entries) = fs::read_dir(path) else { return };
    let mut paths: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
    paths.sort();
    for path in paths {
        if path.file_name().is_some_and(|name| name == ".git") {
            continue;
        }
        if path.is_dir() {
            collect_markdown(&path, source);
        } else if path.extension().is_some_and(|ext| ext == "md") {
            source.push_str(&fs::read_to_string(path).expect("UTF-8 corpus"));
            source.push_str("\n\n");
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
    // One header per process; the comparison script groups all paired rounds.
    println!("fixture\tmode\tbytes\tns");
    for fixture in fixtures(&root) {
        if let Some(output) = &output {
            let allocator = Allocator::new();
            let document =
                Parser::with_options(&allocator, &fixture.source, fixture.options.clone())
                    .parse()
                    .expect("fixture parses");
            let html = HtmlRenderer::new().render(&document);
            fs::write(output.join(format!("{}.html", fixture.name)), html).expect("HTML output");
            let mut ast = String::new();
            write!(&mut ast, "{document:?}").expect("AST formatting");
            fs::write(output.join(format!("{}.ast", fixture.name)), ast).expect("AST output");
        }
        for mode in ["parse", "pipeline"] {
            let ns = measure(
                || {
                    let allocator = Allocator::new();
                    let document = Parser::with_options(
                        &allocator,
                        black_box(&fixture.source),
                        fixture.options.clone(),
                    )
                    .parse()
                    .expect("fixture parses");
                    if mode == "pipeline" {
                        black_box(HtmlRenderer::new().render(black_box(&document)));
                    } else {
                        black_box(&document);
                    }
                },
                millis,
            );
            println!("{}\t{mode}\t{}\t{ns:.3}", fixture.name, fixture.source.len());
        }
    }
}
