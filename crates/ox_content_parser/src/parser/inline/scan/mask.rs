//! Retain every marker in the last SIMD window, not only its first hit.
//!
//! Dense inline markup used to classify overlapping vectors for consecutive
//! tokens. A small structural bitset lets the next query select another hit
//! without loading or classifying the same bytes again. The original mask is
//! kept intact: link parsing can rewind, or jump over code and destinations.

#[cfg(target_arch = "aarch64")]
const BITS_PER_BYTE: usize = 4;
#[cfg(not(target_arch = "aarch64"))]
const BITS_PER_BYTE: usize = 1;

pub(in crate::parser::inline) struct ScanMask {
    start: usize,
    end: usize,
    bits: u64,
}

impl ScanMask {
    pub(in crate::parser::inline) const fn new() -> Self {
        Self { start: 0, end: 0, bits: 0 }
    }

    #[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
    #[inline]
    pub(super) const fn set(&mut self, start: usize, width: usize, bits: u64) {
        self.start = start;
        self.end = start + width;
        self.bits = bits;
    }

    #[inline]
    pub(in crate::parser::inline) fn next(&mut self, bytes: &[u8], mut from: usize) -> usize {
        if from >= self.start && from < self.end {
            let rest = self.bits >> ((from - self.start) * BITS_PER_BYTE);
            if rest != 0 {
                return from + rest.trailing_zeros() as usize / BITS_PER_BYTE;
            }
            from = self.end;
        }
        super::scan_into(bytes, from, self)
    }
}

#[cfg(test)]
mod tests {
    use super::ScanMask;

    fn reference(bytes: &[u8], from: usize) -> usize {
        bytes[from..]
            .iter()
            .position(|&b| super::super::INLINE_SPECIAL[b as usize] != 0)
            .map_or(bytes.len(), |off| from + off)
    }

    #[test]
    fn cached_queries_match_reference_in_both_directions() {
        for len in [0, 1, 7, 15, 16, 17, 31, 32, 33, 47, 63, 64, 65, 97] {
            for value in 0..=255u8 {
                let mut bytes = [b'x'; 97];
                for at in (0..len).step_by(3) {
                    bytes[at] = value;
                }
                let bytes = &bytes[..len];
                let mut cache = ScanMask::new();
                for from in (0..=len).chain((0..=len).rev()) {
                    assert_eq!(cache.next(bytes, from), reference(bytes, from));
                }
                // Jump across windows, then rewind into a cached tail.
                for from in [len / 2, len, 0, len.saturating_sub(7), len / 3, 1.min(len)] {
                    assert_eq!(cache.next(bytes, from), reference(bytes, from));
                }
            }
        }
    }
}
