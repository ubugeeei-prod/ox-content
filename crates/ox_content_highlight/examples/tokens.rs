//! Prints how a snippet tokenizes, one `«kind|text»` run per styled span.
//!
//! ```sh
//! cargo run -p ox_content_highlight --example tokens -- ts path/to/file.ts
//! cargo run -p ox_content_highlight --example tokens -- ts path/to/file.ts --tree
//! ```
//!
//! `--tree` prints the syntax tree instead, which is what a highlight query
//! is written against.
#![allow(clippy::print_stdout, clippy::print_stderr)]

use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let (Some(lang), Some(path)) = (args.next(), args.next()) else {
        eprintln!("usage: tokens <lang> <file>");
        return ExitCode::FAILURE;
    };
    let Ok(code) = std::fs::read_to_string(&path) else {
        eprintln!("cannot read {path}");
        return ExitCode::FAILURE;
    };
    if args.next().as_deref() == Some("--tree") {
        let Some(tree) = ox_content_highlight::syntax_tree(&code, &lang) else {
            eprintln!("no grammar for {lang}");
            return ExitCode::FAILURE;
        };
        print!("{tree}");
        return ExitCode::SUCCESS;
    }
    let Some(html) = ox_content_highlight::highlight_to_html(&code, &lang) else {
        eprintln!("no grammar for {lang}");
        return ExitCode::FAILURE;
    };
    print!("{}", ox_content_highlight::token_notation(&html));
    ExitCode::SUCCESS
}
