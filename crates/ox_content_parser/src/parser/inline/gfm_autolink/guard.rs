//! Keeps `*` and `_` inside a bare URL from acting as emphasis delimiters.
//!
//! The autolink rewrite runs after emphasis has been paired, so a URL whose
//! path holds a pair of underscores — `https://x.com/_name_/status` — used
//! to reach it already split around an `<em>`, and only `https://x.com/`
//! became a link. GFM lets `*`, `_` and `~` occur inside an autolink and
//! only trims them from its end (spec "Autolinks (extension)"), which is
//! what cmark-gfm gets by consuming the URL as soon as it sees one. The
//! inline walk asks this guard before it records a delimiter run, and a run
//! inside a URL is pushed as plain text instead; the rewrite then finds the
//! whole URL in one coalesced text node.

use smallvec::SmallVec;

use super::candidate::CandidateScan;
use super::scan::may_contain_autolink;

/// The bare `scheme://` and `www.` URLs of one inline sequence, found the
/// first time a delimiter run asks.
///
/// Email candidates are left out, as cmark-gfm leaves them to its
/// post-pass: emphasis in front of an `@` stays emphasis.
pub(in crate::parser::inline) struct BareUrls {
    /// Sorted, non-overlapping `start..end` byte ranges; `None` until the
    /// first lookup.
    ranges: Option<SmallVec<[(usize, usize); 2]>>,
}

impl BareUrls {
    pub(in crate::parser::inline) const fn new() -> Self {
        Self { ranges: None }
    }

    /// End of the text a `*`/`_` run at `pos` makes when it sits inside a
    /// bare URL: the run, cut off where the URL ends. `None` leaves the run
    /// to be read as a delimiter.
    pub(in crate::parser::inline) fn delimiter_text_end(
        &mut self,
        content: &str,
        pos: usize,
    ) -> Option<usize> {
        let bytes = content.as_bytes();
        let marker = *bytes.get(pos).filter(|byte| matches!(byte, b'*' | b'_'))?;
        let url_end = self.end_covering(content, pos)?;
        let run = bytes[pos..].iter().take_while(|&&byte| byte == marker).count();
        Some((pos + run).min(url_end))
    }

    /// End of the bare URL whose interior holds byte `pos` of `content`,
    /// or `None` when no URL covers it.
    fn end_covering(&mut self, content: &str, pos: usize) -> Option<usize> {
        let ranges = self.ranges.get_or_insert_with(|| url_ranges(content));
        let index = ranges.partition_point(|&(_, end)| end <= pos);
        ranges.get(index).filter(|&&(start, _)| start < pos).map(|&(_, end)| end)
    }
}

fn url_ranges(content: &str) -> SmallVec<[(usize, usize); 2]> {
    crate::profile_span_detail!("parser::gfm_autolink_guard");
    let mut ranges = SmallVec::new();
    let Some(scan) = may_contain_autolink(content) else {
        return ranges;
    };
    let mut candidates = CandidateScan::new(content, scan);
    while let Some(candidate) = candidates.next() {
        if candidate.href_prefix != "mailto:" {
            ranges.push((candidate.start, candidate.end));
        }
    }
    ranges
}
