//! Escaping that stops at `://`, for the renderer's autolink gate.

use super::nibble::ESCAPE_SCHEME_NIBBLES;
use super::{ESCAPE_SCHEME_PADDED, escape_mask, fused, has_zero, short, splat, write_escaped_into};

/// [`escape_mask`] plus `:`. Each term's lowest set bit is a true match, so
/// the union's is too.
#[inline]
const fn escape_scheme_mask(word: u64) -> u64 {
    escape_mask(word) | has_zero(word ^ splat(b':'))
}

/// Escapes `s` into `out` like [`write_escaped_into`], unless `s` contains
/// `://`: then `out` is left as it was and the result is `false`.
///
/// The default autolink patterns need `://`, and text without it is escaped
/// as is. Asking first used to cost a pass of its own over every text node;
/// here the escape classifier also flags `:`, and only a `:` followed by
/// `//` stops it.
#[inline]
pub(in crate::html) fn write_escaped_unless_scheme(out: &mut String, s: &str) -> bool {
    crate::profile_span_detail!("renderer::escape_text");
    if s.len() < 16 {
        return short::escape_short::<true>(out, s, escape_scheme_mask, &ESCAPE_SCHEME_PADDED);
    }
    if let Some(done) =
        fused::escape_vector::<true>(out, s, &ESCAPE_SCHEME_PADDED, &ESCAPE_SCHEME_NIBBLES)
    {
        return done;
    }
    if memchr::memmem::find(s.as_bytes(), b"://").is_some() {
        return false;
    }
    write_escaped_into(out, s);
    true
}

#[cfg(test)]
mod tests {
    use super::write_escaped_unless_scheme;
    use crate::html::escape::write_escaped_into;

    #[test]
    fn stops_exactly_at_scheme_separators() {
        // `:` and `/` around every escape byte, at lengths across the word
        // path, the vector steps and the shifted tail.
        let alphabet = b"ab:/<>&\"' x";
        let mut state = 0x9E37_79B9_7F4A_7C15u64;
        for len in 0..80usize {
            for _ in 0..200 {
                let mut text = String::with_capacity(len);
                for _ in 0..len {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    text.push(char::from(alphabet[(state % alphabet.len() as u64) as usize]));
                }
                let mut out = String::from("kept:");
                let done = write_escaped_unless_scheme(&mut out, &text);
                assert_eq!(done, !text.contains("://"), "{text:?}");
                let mut expected = String::from("kept:");
                if done {
                    write_escaped_into(&mut expected, &text);
                }
                assert_eq!(out, expected, "{text:?}");
            }
        }
    }
}
