//! Byte-level trims with the exact results of their `str` counterparts.
//!
//! `str::trim` and friends test `char::is_whitespace`, and a char-array
//! pattern such as `[' ', '\t']` goes through the generic char searcher:
//! both decode the line one UTF-8 scalar at a time even when every byte at
//! the edge is ASCII, which is nearly always. These walk bytes instead and
//! hand over to the `str` method only at the first non-ASCII byte, so the
//! answer never differs from the method they replace.

/// `char::is_whitespace` restricted to ASCII: space and `\t`..=`\r`
/// (`\x0B` included, unlike `u8::is_ascii_whitespace`).
#[inline]
const fn is_ascii_ws(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t'..=b'\r')
}

pub(in crate::parser) trait FastTrim {
    /// Same result as `str::trim`.
    fn trim_ws(&self) -> &str;
    /// Same result as `str::trim_start`.
    fn trim_ws_start(&self) -> &str;
    /// Same result as `str::trim_end`.
    fn trim_ws_end(&self) -> &str;
    /// Same result as `str::trim_start_matches([' ', '\t'])`.
    fn trim_blank_start(&self) -> &str;
    /// Same result as `str::trim_end_matches([' ', '\t'])`.
    fn trim_blank_end(&self) -> &str;
}

impl FastTrim for str {
    #[inline]
    fn trim_ws(&self) -> &str {
        self.trim_ws_start().trim_ws_end()
    }

    #[inline]
    fn trim_ws_start(&self) -> &str {
        let bytes = self.as_bytes();
        let mut i = 0;
        while i < bytes.len() && is_ascii_ws(bytes[i]) {
            i += 1;
        }
        // An ASCII byte here is not whitespace, so trimming stops at a char
        // boundary. Only a multi-byte char can still be Unicode whitespace.
        if i < bytes.len() && !bytes[i].is_ascii() {
            return self[i..].trim_start();
        }
        &self[i..]
    }

    #[inline]
    fn trim_ws_end(&self) -> &str {
        let bytes = self.as_bytes();
        let mut end = bytes.len();
        while end > 0 && is_ascii_ws(bytes[end - 1]) {
            end -= 1;
        }
        if end > 0 && !bytes[end - 1].is_ascii() {
            return self[..end].trim_end();
        }
        &self[..end]
    }

    #[inline]
    fn trim_blank_start(&self) -> &str {
        let bytes = self.as_bytes();
        let mut i = 0;
        while i < bytes.len() && matches!(bytes[i], b' ' | b'\t') {
            i += 1;
        }
        &self[i..]
    }

    #[inline]
    fn trim_blank_end(&self) -> &str {
        let bytes = self.as_bytes();
        let mut end = bytes.len();
        while end > 0 && matches!(bytes[end - 1], b' ' | b'\t') {
            end -= 1;
        }
        &self[..end]
    }
}

#[cfg(test)]
mod tests {
    use super::FastTrim;

    const SAMPLES: &[&str] = &[
        "",
        " ",
        "\t",
        "\x0B\x0C\r\n",
        "a",
        "  a  ",
        "\ta\t",
        " \u{a0}a\u{a0} ",
        "\u{3000}x\u{3000}",
        "\u{2028} \u{2029}",
        " \u{85}y\u{85} ",
        "é ",
        " é",
        "\u{1680}",
        "x\u{200b}",
        " \t \u{2003}mid dle\u{2003} \t ",
        "\u{feff}bom",
        "日本語　",
    ];

    #[test]
    fn matches_std_trims() {
        for sample in SAMPLES {
            assert_eq!(sample.trim_ws(), sample.trim(), "{sample:?}");
            assert_eq!(sample.trim_ws_start(), sample.trim_start(), "{sample:?}");
            assert_eq!(sample.trim_ws_end(), sample.trim_end(), "{sample:?}");
            assert_eq!(sample.trim_blank_start(), sample.trim_start_matches([' ', '\t']));
            assert_eq!(sample.trim_blank_end(), sample.trim_end_matches([' ', '\t']));
        }
    }

    #[test]
    fn matches_std_trims_on_every_char_pair() {
        // Every char whose class could matter at an edge, in every pair.
        let chars =
            [' ', '\t', '\n', '\x0B', '\x0C', '\r', 'a', '\u{85}', '\u{a0}', '\u{2000}', 'é'];
        let mut buf = [0u8; 16];
        for &a in &chars {
            for &b in &chars {
                for &c in &chars {
                    let mut len = 0;
                    for ch in [a, b, c] {
                        len += ch.encode_utf8(&mut buf[len..]).len();
                    }
                    let s = core::str::from_utf8(&buf[..len]).unwrap();
                    assert_eq!(s.trim_ws(), s.trim(), "{s:?}");
                    assert_eq!(s.trim_ws_start(), s.trim_start(), "{s:?}");
                    assert_eq!(s.trim_ws_end(), s.trim_end(), "{s:?}");
                    assert_eq!(s.trim_blank_start(), s.trim_start_matches([' ', '\t']));
                    assert_eq!(s.trim_blank_end(), s.trim_end_matches([' ', '\t']));
                }
            }
        }
    }
}
