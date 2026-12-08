// The caller verifies ASCII for the source and every requested scope. Source
// paths collapse empty segments; requested scopes deliberately do not.
pub(super) fn matches(source: &str, scopes: &[String]) -> bool {
    scopes.iter().any(|scope| {
        let mut segments = source.split('/').filter(|segment| !segment.is_empty());
        for expected in scope.split('/') {
            let Some(actual) = segments.next() else {
                return false;
            };
            if !actual.eq_ignore_ascii_case(expected) {
                return false;
            }
        }
        // The final nonempty source segment is the document, never a scope.
        segments.next().is_some()
    })
}
