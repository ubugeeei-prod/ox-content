//! Differential tests: the gate against the three-search pre-flight it
//! replaced.

use memchr::{memchr, memmem};

use super::{check_starts, may_contain_autolink};
use crate::parser::inline::gfm_autolink::scan::scheme_is_markdown_destination;

/// The three-search pre-flight this module replaced.
fn reference(content: &str) -> Option<bool> {
    let bytes = content.as_bytes();
    if memchr(b'@', bytes).is_some() || memmem::find(bytes, b"www.").is_some() {
        return Some(true);
    }
    let bare =
        memmem::find_iter(bytes, b"://").any(|at| !scheme_is_markdown_destination(bytes, at));
    bare.then_some(false)
}

fn check(content: &str) {
    let got = may_contain_autolink(content).map(|scan| scan.may_have_www);
    assert_eq!(got, reference(content), "{content:?}");
    let mut bare = false;
    let email_or_www = check_starts(content.as_bytes(), 0, content.len(), &mut bare);
    let bytes_only = if email_or_www { Some(true) } else { bare.then_some(false) };
    assert_eq!(bytes_only, reference(content), "byte loop {content:?}");
}

#[test]
fn matches_the_three_search_preflight_at_every_offset() {
    let needles =
        ["@", "www.", "://", "http://", "](https://", "](ftp://", "ww.", "w ww.", ":/", "wwww."];
    for len in 0..70 {
        for needle in needles {
            for at in 0..=len {
                let mut text = "a".repeat(len);
                text.insert_str(at, needle);
                check(&text);
                // A destination before a bare scheme, and the reverse.
                check(&(text.clone() + " [x](https://e.x) http://b"));
                check(&("[x](https://e.x) ".to_owned() + &text));
            }
        }
    }
}

#[test]
fn prose_and_links_round_trip() {
    for content in [
        "",
        "plain prose without any needles at all, long enough for vectors",
        "see [docs](https://example.com/path) for more details in here",
        "see [docs](https://example.com/path) or https://bare.example",
        "contact me@example.com today, it is a long sentence too",
        "visit www.example.com for the long version of this sentence",
        "WWW.EXAMPLE.COM is uppercase and not a www. needle at all hmm",
        "Note: ratios like 1:1 and paths like a/b//c are not schemes",
        "ends with an at sign, exactly seventeen+ bytes long @",
        "ww ww ww ww ww ww ww ww ww ww ww ww ww ww ww ww ww ww ww ww",
    ] {
        check(content);
    }
}
