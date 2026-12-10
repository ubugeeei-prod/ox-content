use super::tag::ParsedStartTag;

#[derive(Debug, Clone)]
pub(super) struct TagMatch {
    pub(super) end: usize,
    pub(super) tag: ParsedStartTag,
}

/// The offset just past the `>` that ends the tag opening at `start`.
///
/// A `>` inside a quoted attribute value does not end the tag. The scan jumps
/// between the three bytes that matter rather than stepping through each one:
/// a highlighted block is mostly `<span style="color:var(…)">` runs, whose
/// tags are long values with nothing in them to look at.
pub(super) fn find_tag_end(html: &str, start: usize) -> Option<usize> {
    let bytes = html.as_bytes();
    let mut index = start;

    loop {
        let at = index + memchr::memchr3(b'"', b'\'', b'>', bytes.get(index..)?)?;
        let byte = bytes[at];
        if byte == b'>' {
            return Some(at + 1);
        }
        // An unclosed quote runs to the end of the input, so the tag never
        // ends.
        index = at + 1 + memchr::memchr(byte, &bytes[at + 1..])? + 1;
    }
}

/// Where a start tag is and what it is called, found without parsing it.
///
/// Most callers only branch on the name: a highlighted block is mostly color
/// spans that are copied through untouched, and a document scan only looks
/// for `<pre>` and `<code>`. Allocating every attribute of every tag to answer
/// that was the bulk of the splice's cost.
#[derive(Debug, Clone, Copy)]
pub(super) struct TagBounds {
    pub(super) start: usize,
    pub(super) end: usize,
    name_end: usize,
}

impl TagBounds {
    pub(super) fn name<'a>(&self, html: &'a str) -> &'a str {
        &html[self.start + 1..self.name_end]
    }

    pub(super) fn raw<'a>(&self, html: &'a str) -> &'a str {
        &html[self.start..self.end]
    }

    /// The tag with its attributes.
    pub(super) fn parse(&self, html: &str) -> Option<ParsedStartTag> {
        ParsedStartTag::parse(self.raw(html))
    }
}

/// The next start tag at or after `from`, unparsed.
///
/// Every tag this finds parses: it opens with `<` and a letter, so it is not a
/// closing tag and its name is not empty, and [`find_tag_end`] ends it at a
/// `>`. [`TagBounds::parse`] therefore never declines one, which is what lets
/// a caller decide from the name alone whether to parse at all.
pub(super) fn find_next_tag_bounds(html: &str, from: usize) -> Option<TagBounds> {
    let bytes = html.as_bytes();
    let mut index = from;

    while index < bytes.len() {
        let relative = html[index..].find('<')?;
        let start = index + relative;
        let next = bytes.get(start + 1)?;

        if !next.is_ascii_alphabetic() {
            index = start + 1;
            continue;
        }

        let end = find_tag_end(html, start)?;
        // The name runs as `ParsedStartTag::parse` reads it: to whitespace or
        // `/`, and never into the closing `>`.
        let name_end = bytes[start + 1..end - 1]
            .iter()
            .position(|&byte| byte.is_ascii_whitespace() || byte == b'/')
            .map_or(end - 1, |offset| start + 1 + offset);
        return Some(TagBounds { start, end, name_end });
    }

    None
}

pub(super) fn find_next_start_tag(html: &str, from: usize) -> Option<TagMatch> {
    let bounds = find_next_tag_bounds(html, from)?;
    Some(TagMatch { end: bounds.end, tag: bounds.parse(html)? })
}

pub(super) fn collect_pre_blocks(html: &str) -> Vec<(usize, usize)> {
    let mut blocks = Vec::new();
    let mut index = 0;

    while let Some(tag) = find_next_tag_bounds(html, index) {
        if tag.name(html) == "pre" {
            let Some(relative_end) = html[tag.end..].find("</pre>") else {
                break;
            };
            let end = tag.end + relative_end + "</pre>".len();
            blocks.push((tag.start, end));
            index = end;
        } else {
            index = tag.end;
        }
    }

    blocks
}

/// Spans of every standalone `<code>` element — one not wrapped in a `<pre>`.
///
/// Inline `<code class="language-…">` elements carry the API signatures the
/// docs generator emits, and the highlighter treats them like any other
/// snippet. Whole `<pre>` regions are stepped over rather than descended into,
/// so a block's own `<code>` is never mistaken for one of these.
pub(super) fn collect_inline_code(html: &str) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let mut index = 0;

    while let Some(tag) = find_next_tag_bounds(html, index) {
        match tag.name(html) {
            "pre" => {
                let Some(relative_end) = html[tag.end..].find("</pre>") else {
                    break;
                };
                index = tag.end + relative_end + "</pre>".len();
            }
            "code" => {
                let Some(relative_end) = html[tag.end..].find("</code>") else {
                    break;
                };
                let end = tag.end + relative_end + "</code>".len();
                spans.push((tag.start, end));
                index = end;
            }
            _ => index = tag.end,
        }
    }

    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The byte-at-a-time scan the jumping one replaced, as the reference.
    fn reference_tag_end(html: &str, start: usize) -> Option<usize> {
        let mut quote: Option<u8> = None;
        for (index, &byte) in html.as_bytes().iter().enumerate().skip(start) {
            match quote {
                Some(open) if byte == open => quote = None,
                Some(_) => {}
                None if byte == b'"' || byte == b'\'' => quote = Some(byte),
                None if byte == b'>' => return Some(index + 1),
                None => {}
            }
        }
        None
    }

    #[test]
    fn tag_end_matches_a_byte_by_byte_scan() {
        let cases = [
            "<span>",
            "<span style=\"a>b\">x",
            "<span title='it\"s'>x",
            "<a href=\"x\" title='>' data-x=\"'\">",
            "<span style=\"unclosed>",
            "<span title='unclosed>",
            "<span",
            "<br/>",
            "<p a=\"\" b=''>",
            "<span style=\"color:var(--octc-syntax-token-keyword, #ff7b72)\">const</span>",
        ];
        for case in cases {
            for start in 0..case.len() {
                assert_eq!(
                    find_tag_end(case, start),
                    reference_tag_end(case, start),
                    "{case:?} @ {start}"
                );
            }
        }
    }

    #[test]
    fn bounds_name_the_tag_as_the_parser_does() {
        for html in ["x <span class=\"line\">", "<br/>", "<pre\tclass=a>", "<code>", "<a\nhref=x>"]
        {
            let bounds = find_next_tag_bounds(html, 0).expect(html);
            let parsed = bounds.parse(html).expect("every found tag parses");
            assert_eq!(bounds.name(html), parsed.name, "{html:?}");
        }
        assert!(find_next_tag_bounds("a < b and </c> <1>", 0).is_none());
    }
}
