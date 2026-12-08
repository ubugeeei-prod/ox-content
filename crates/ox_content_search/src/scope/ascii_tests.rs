use super::*;

fn reference(id: &str, url: &str, scopes: &[String]) -> bool {
    if scopes.is_empty() {
        return true;
    }
    let expected = get_search_document_scopes(id, url);
    scopes.iter().any(|scope| expected.contains(&scope.to_lowercase()))
}

fn check(id: &str, url: &str, scopes: &[String]) {
    assert_eq!(
        matches_search_scopes(id, url, scopes),
        reference(id, url, scopes),
        "id={id:?}, url={url:?}, scopes={scopes:?}"
    );
}

#[test]
fn exhaustive_short_ascii_paths_preserve_segment_and_filename_rules() {
    let mut paths = vec![String::new()];
    let mut level = paths.clone();
    for _ in 0..6 {
        level = level
            .iter()
            .flat_map(|prefix| ['a', 'A', 'b', '/'].map(|c| format!("{prefix}{c}")))
            .collect();
        paths.extend(level.iter().cloned());
    }
    for path in &paths {
        for scope in ["", "a", "A", "b", "a/b", "a/a", "A/B", "/a", "a/", "a//b", "a/b/a", "/"] {
            check(path, "/fallback/page", &[scope.to_string()]);
            check("", path, &[scope.to_string()]);
        }
        check(path, "/fallback/page", &["missing".to_string(), "a".to_string()]);
        check(path, "/fallback/page", &[]);
    }
}

#[test]
fn unicode_case_folding_and_url_fallback_stay_unchanged() {
    for path in [
        "API/math/index",
        "///API//Math///index///",
        "api/",
        "api",
        "",
        "İ/文書/index",
        "\u{212a}/文書/index",
        "東京/guide/index",
        "Straße/guide/index",
        "http://EXAMPLE.com/api/index",
    ] {
        for scope in [
            "api",
            "API/math",
            "api/math/index",
            "i\u{307}",
            "k",
            "\u{212a}",
            "東京",
            "straße/guide",
            "http:/example.com/api",
            "http://example.com/api",
        ] {
            check(path, "fallback/page", &[scope.to_string()]);
            check("", path, &[scope.to_string()]);
            check(path, "fallback/page", &["missing".to_string(), scope.to_string()]);
        }
    }
}
