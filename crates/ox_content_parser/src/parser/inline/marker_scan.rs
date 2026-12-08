//! Where the next byte that can start an inline construct is.
//!
//! Split out of `inline.rs` so the walk itself stays readable: this file is
//! two cursors and the rule for when they have to be recomputed.

use memchr::memchr;

use super::scan::ScanMask;

/// A memo for one forward byte scan over a fixed slice.
///
/// Both scans below are position-independent: when the next hit at or
/// after `origin` is `hit`, it is still `hit` for every position in
/// `origin..=hit`. Recomputing only when the cursor leaves that window is
/// what keeps the walk linear.
#[derive(Clone, Copy)]
pub(in crate::parser) struct ForwardScan {
    origin: usize,
    hit: usize,
}

impl ForwardScan {
    pub(super) const fn new() -> Self {
        // `usize::MAX` cannot be a real origin, so the first lookup always
        // computes.
        Self { origin: usize::MAX, hit: 0 }
    }

    pub(super) fn hit(&mut self, from: usize, find: impl FnOnce(usize) -> usize) -> usize {
        if from < self.origin || from > self.hit {
            self.origin = from;
            self.hit = find(from);
        }
        self.hit
    }
}

/// Where the next byte that can start an inline construct is.
///
/// `{` is not in the classifier's byte set, so with MDX on it was found by
/// scanning to the next real marker first and then searching the span in
/// between. In prose whose only markers are braces that first scan runs to
/// the end of the content — for every brace — so a line of `{a} ` cost
/// O(n²): 32 KiB took 6.8 ms against 0.005 ms without MDX, growing x15 for
/// every x4 of input. Caching both scans costs two words and removes the
/// repeat.
pub(super) struct InlineMarkerScan {
    special: ForwardScan,
    mask: ScanMask,
    optional: Option<OptionalMarkerScans>,
}

struct OptionalMarkerScans {
    brace: ForwardScan,
    caret: ForwardScan,
    dollar: ForwardScan,
    math: bool,
    mdx: bool,
    superscript: bool,
}

impl InlineMarkerScan {
    pub(super) const fn new(mdx: bool, superscript: bool, math: bool) -> Self {
        Self {
            special: ForwardScan::new(),
            mask: ScanMask::new(),
            // Default CommonMark parsing needs only the core marker cursor.
            // Keep extension cursors dormant until an option enables them.
            optional: if mdx || superscript || math {
                Some(OptionalMarkerScans {
                    brace: ForwardScan::new(),
                    caret: ForwardScan::new(),
                    dollar: ForwardScan::new(),
                    math,
                    mdx,
                    superscript,
                })
            } else {
                None
            },
        }
    }

    pub(super) fn next(&mut self, bytes: &[u8], from: usize) -> usize {
        let mut special = self.special.hit(from, |at| self.mask.next(bytes, at));
        let Some(optional) = self.optional.as_mut() else {
            return special;
        };
        if optional.mdx {
            let brace = optional
                .brace
                .hit(from, |at| memchr(b'{', &bytes[at..]).map_or(bytes.len(), |rel| at + rel));
            special = special.min(brace);
        }
        if optional.superscript {
            let caret = optional
                .caret
                .hit(from, |at| memchr(b'^', &bytes[at..]).map_or(bytes.len(), |rel| at + rel));
            special = special.min(caret);
        }
        if optional.math {
            let dollar = optional
                .dollar
                .hit(from, |at| memchr(b'$', &bytes[at..]).map_or(bytes.len(), |rel| at + rel));
            special = special.min(dollar);
        }
        special
    }
}
