//! Vector classifier tables for the escape scanners.
//!
//! Both needle sets are small and split cleanly by high nibble, which makes
//! them expressible as a pair of 16-entry tables — exactly what a vector
//! shuffle holds. `vqtbl1q_u8` on aarch64 and `pshufb` on x86-64 are the
//! same instruction for this purpose, so both paths run the identical
//! classifier and are covered by the same differential tests in the parent
//! module.

/// Nibble-pair classifier tables for the vector paths, one pair per
/// escaper.
///
/// A byte is flagged iff `low[b & 0x0F] & high[b >> 4]` is nonzero. Both
/// needle sets split cleanly by high nibble — `"`/`&`/`'` and ` `/`"`/`&`
/// sit at `0x2_`, `<`/`>` at `0x3_` — so two bits describe each set
/// exactly, admitting no other byte (digits share the `0x3_` row but not
/// the low nibbles, and every byte >= 0x80 maps to a zero high entry).
///
/// Sixteen entries is what a vector shuffle holds: `vqtbl1q_u8` and
/// `pshufb` classify all sixteen lanes in one instruction.
pub(super) struct NibbleTables {
    pub(super) low: [u8; 16],
    pub(super) high: [u8; 16],
}

pub(super) const ESCAPE_NIBBLES: NibbleTables = NibbleTables {
    //          0     1     2     3  4  5     6     7  8  9  A  B     C  D     E  F
    low: [0, 0, 0x01, 0, 0, 0, 0x01, 0x01, 0, 0, 0, 0, 0x02, 0, 0x02, 0],
    high: [0, 0, 0x01, 0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
};

/// [`ESCAPE_NIBBLES`] plus `:` (0x3A), which shares the `0x3_` row bit
/// with `<` and `>` and adds only its own low nibble, so the set stays
/// exact.
pub(super) const ESCAPE_SCHEME_NIBBLES: NibbleTables = NibbleTables {
    low: [0, 0, 0x01, 0, 0, 0, 0x01, 0x01, 0, 0, 0x02, 0, 0x02, 0, 0x02, 0],
    high: ESCAPE_NIBBLES.high,
};

pub(super) const URL_ESCAPE_NIBBLES: NibbleTables = NibbleTables {
    low: [0x01, 0, 0x01, 0, 0, 0, 0x01, 0, 0, 0, 0, 0, 0x02, 0, 0x02, 0],
    high: [0, 0, 0x01, 0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
};
