//! Syntax colors and line washes, settled together.
//!
//! A syntax color is painted on more than one surface: the code surface, and
//! that surface under the wash an annotated line carries — a keyword on a
//! highlighted line is still text. Each color is therefore held to WCAG AA
//! against every one of them. Documentation is read by people who did not
//! choose its color scheme, and a comment in a code sample is often the
//! explanation.
//!
//! The palette's own values give way last. A color that already reads on the
//! code surface is written back exactly as the palette spelled it, and a wash
//! is weakened before such a color is touched. Only a color that still falls
//! short under the weakest wash moves, and then in lightness alone, keeping
//! its hue.

use crate::color_math::{contrast, flatten, mix_hex, readable};
use crate::colors::ColorMode;

/// The contrast ratio every syntax color is moved to when it falls short:
/// WCAG 2.x level AA for body-sized text is 4.5, and the hair above it is so
/// that a browser blending a wash in floating point, where this rounds the
/// blend to 8-bit channels, cannot land a color just under the line.
const SYNTAX_CONTRAST: f64 = 4.56;

/// The weakest a wash is allowed to get, as a share of its marker color.
/// Below this an annotated line stops reading as annotated.
const WASH_FLOOR: u8 = 10;

/// One line wash: the token it is written to, its marker color, and the share
/// of that color laid over the code surface.
pub(crate) struct Wash {
    pub(crate) token: &'static str,
    pub(crate) color: String,
    pub(crate) amount: u8,
}

/// Colors mixed from the code text when a palette names none.
const DERIVED: &[&str] = &["syntax-token-comment", "syntax-token-punctuation"];

/// Whether the palette itself names the color `token` otherwise derives.
fn derived_is_pinned(mode: &ColorMode, token: &str) -> bool {
    match token {
        "syntax-token-comment" => mode.syntax_value(|syntax| syntax.comment.as_ref()).is_some(),
        "syntax-token-punctuation" => {
            mode.syntax_value(|syntax| syntax.punctuation.as_ref()).is_some()
        }
        _ => true,
    }
}

pub(crate) struct Settled {
    pub(crate) washes: Vec<Wash>,
    /// Every `syntax-*` color except the background, in emission order.
    pub(crate) syntax: Vec<(&'static str, String)>,
}

/// `mode`'s syntax colors and washes. `code` is whichever mode's accents read
/// better on this code surface, and supplies the defaults a palette leaves
/// unset.
pub(crate) fn settle(mode: &ColorMode, code: &ColorMode) -> Settled {
    let surface = &mode.code_bg;
    let pick = |field: fn(&crate::colors::SyntaxColors) -> Option<&String>, fallback: &str| {
        mode.syntax_value(field).unwrap_or_else(|| fallback.to_string())
    };
    let string = pick(|syntax| syntax.string.as_ref(), &code.green);

    let palette: Vec<(&'static str, String)> = vec![
        ("syntax-foreground", pick(|syntax| syntax.foreground.as_ref(), &mode.code_text)),
        (
            "syntax-token-comment",
            pick(|syntax| syntax.comment.as_ref(), &mix_hex(&mode.code_text, 55, surface)),
        ),
        (
            "syntax-token-punctuation",
            pick(|syntax| syntax.punctuation.as_ref(), &mix_hex(&mode.code_text, 72, surface)),
        ),
        ("syntax-token-keyword", pick(|syntax| syntax.keyword.as_ref(), &code.magenta)),
        ("syntax-token-string", string.clone()),
        (
            "syntax-token-string-expression",
            pick(|syntax| syntax.string_expression.as_ref(), &string),
        ),
        ("syntax-token-constant", pick(|syntax| syntax.constant.as_ref(), &code.yellow)),
        ("syntax-token-function", pick(|syntax| syntax.function.as_ref(), &code.blue)),
        ("syntax-token-parameter", pick(|syntax| syntax.parameter.as_ref(), &code.red)),
        ("syntax-token-link", pick(|syntax| syntax.link.as_ref(), &code.cyan)),
        // What a `diff` fence paints added and removed lines with.
        ("syntax-token-inserted", code.green.clone()),
        ("syntax-token-deleted", code.red.clone()),
    ];

    // As painted — alpha composited — then moved until each reads on the code
    // surface itself.
    let painted: Vec<String> = palette.iter().map(|(_, color)| flatten(color, surface)).collect();
    let mut settled: Vec<String> =
        painted.iter().map(|color| readable(color, surface, SYNTAX_CONTRAST)).collect();

    // Each wash is as strong as the palette's untouched colors allow, down to
    // the floor. A color that had to move anyway, or that this generator
    // derived rather than read from the palette, does not hold a wash back:
    // it moves again below.
    let protected: Vec<bool> = palette
        .iter()
        .zip(painted.iter().zip(&settled))
        .map(|((token, _), (painted, settled))| {
            painted == settled && (!DERIVED.contains(token) || derived_is_pinned(mode, token))
        })
        .collect();
    let preferred: [(&'static str, &String, u8); 6] = [
        ("color-code-line-highlight", &mode.blue, 12),
        ("color-code-line-warning", &mode.yellow, 14),
        ("color-code-line-error", &mode.red, 14),
        ("color-code-line-add", &mode.green, 12),
        ("color-code-line-remove", &mode.red, 12),
        ("color-code-line-focus", &mode.primary, 12),
    ];
    let washes: Vec<Wash> = preferred
        .into_iter()
        .map(|(token, color, strongest)| {
            let reads = |amount: &u8| {
                let washed = mix_hex(color, *amount, surface);
                settled
                    .iter()
                    .zip(&protected)
                    .filter(|(_, protected)| **protected)
                    .all(|(ink, _)| contrast(ink, &washed) >= SYNTAX_CONTRAST)
            };
            let amount = (WASH_FLOOR..=strongest).rev().find(reads).unwrap_or(WASH_FLOOR);
            Wash { token, color: color.clone(), amount }
        })
        .collect();

    // Whatever still falls short under a wash at its floor moves once more.
    for wash in &washes {
        let washed = mix_hex(&wash.color, wash.amount, surface);
        for ink in &mut settled {
            *ink = readable(ink, &washed, SYNTAX_CONTRAST);
        }
    }

    let syntax = palette
        .into_iter()
        .zip(painted)
        .zip(settled)
        .map(|(((token, written), painted), settled)| {
            (token, if settled == painted { written } else { settled })
        })
        .collect();
    Settled { washes, syntax }
}
