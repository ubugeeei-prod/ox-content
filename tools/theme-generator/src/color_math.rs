pub(crate) fn mix(color: &str, amount: u8) -> String {
    mix_into(color, amount, "transparent")
}

pub(crate) fn mix_into(color: &str, amount: u8, into: &str) -> String {
    format!("color-mix(in srgb, {color} {amount}%, {into})")
}

pub(crate) fn rgb_triplet(hex: &str) -> (u8, u8, u8) {
    let value = hex.trim_start_matches('#');
    let value = value.get(..6).unwrap_or(value);
    let parsed = u32::from_str_radix(value, 16).unwrap_or(0);

    (((parsed >> 16) & 255) as u8, ((parsed >> 8) & 255) as u8, (parsed & 255) as u8)
}

pub(crate) fn rgb_triplet_text(hex: &str) -> String {
    let (red, green, blue) = rgb_triplet(hex);
    format!("{red}, {green}, {blue}")
}

pub(crate) fn contrast(a: &str, b: &str) -> f64 {
    let (light, dark) = sorted_luminance(a, b);
    (light + 0.05) / (dark + 0.05)
}

pub(crate) fn ensure_contrast(color: &str, background: &str, target: f64) -> String {
    if contrast(color, background) >= target {
        return color.to_string();
    }

    let toward = if luminance(background) > 0.4 { 0.0 } else { 255.0 };
    let base = rgb_triplet(color);
    for step in 1..=25 {
        let ratio = f64::from(step) * 0.04;
        let mixed = [
            to_hex((toward - f64::from(base.0)).mul_add(ratio, f64::from(base.0))),
            to_hex((toward - f64::from(base.1)).mul_add(ratio, f64::from(base.1))),
            to_hex((toward - f64::from(base.2)).mul_add(ratio, f64::from(base.2))),
        ]
        .join("");
        let candidate = format!("#{mixed}");
        if contrast(&candidate, background) >= target {
            return candidate;
        }
    }

    if toward == 0.0 { "#000000" } else { "#ffffff" }.to_string()
}

/// The sRGB mix `color-mix(in srgb, color amount%, into)` resolves to.
///
/// Computed rather than left as an expression wherever the result has to be
/// measured: a contrast ratio cannot be read off an unresolved `color-mix()`.
pub(crate) fn mix_hex(color: &str, amount: u8, into: &str) -> String {
    let ratio = f64::from(amount) / 100.0;
    let a = <[u8; 3]>::from(rgb_triplet(color));
    let b = <[u8; 3]>::from(rgb_triplet(into));
    let mixed: Vec<String> = a
        .iter()
        .zip(b)
        .map(|(a, b)| to_hex(f64::from(*a).mul_add(ratio, f64::from(b) * (1.0 - ratio))))
        .collect();
    format!("#{}", mixed.join(""))
}

/// `color` as it paints over `background`: an `#rrggbbaa` value composited,
/// anything else unchanged.
///
/// Some upstream palettes dim a token with alpha instead of naming a darker
/// color. What a reader sees is the blend, so the blend is what gets measured.
pub(crate) fn flatten(color: &str, background: &str) -> String {
    let value = color.trim_start_matches('#');
    let Some(alpha) = value.get(6..8).and_then(|alpha| u8::from_str_radix(alpha, 16).ok()) else {
        return color.to_string();
    };
    let amount = (f64::from(alpha) / 255.0 * 100.0).round().clamp(0.0, 100.0) as u8;
    mix_hex(color, amount, background)
}

/// `color`, moved along its own lightness until it reads against
/// `background` at `target`.
///
/// A color that already clears the ratio is returned untouched, so a palette
/// that was legible keeps its exact values. One that does not is shifted in
/// OKLCH: hue is held, chroma is only given up where the gamut runs out, and
/// lightness moves the shortest distance that reaches the ratio. That keeps
/// Ayu's yellow a yellow — a darker one — where mixing toward black or white
/// would have arrived at a grey.
pub(crate) fn readable(color: &str, background: &str, target: f64) -> String {
    if contrast(color, background) >= target {
        return color.to_string();
    }

    let [lightness, green_red, blue_yellow] = oklab(color);
    let chroma = green_red.hypot(blue_yellow);
    let hue = blue_yellow.atan2(green_red);
    // Away from the surface: lighter on a dark one, darker on a light one.
    let ends: [f64; 2] = if luminance(background) < 0.18 { [1.0, 0.0] } else { [0.0, 1.0] };

    for end in ends {
        for step in 1..=200 {
            let shifted = (end - lightness).mul_add(f64::from(step) / 200.0, lightness);
            let candidate = oklch_hex(shifted, chroma, hue);
            if contrast(&candidate, background) >= target {
                return candidate;
            }
        }
    }
    if luminance(background) < 0.18 { "#ffffff" } else { "#000000" }.to_string()
}

/// The sRGB color nearest `lightness`/`chroma`/`hue`, giving up chroma until
/// it fits the gamut.
fn oklch_hex(lightness: f64, chroma: f64, hue: f64) -> String {
    let mut scale = 1.0;
    loop {
        let rgb =
            oklab_to_linear([lightness, chroma * scale * hue.cos(), chroma * scale * hue.sin()]);
        let in_gamut = rgb.iter().all(|channel| (-0.0005..=1.0005).contains(channel));
        if in_gamut || scale <= 0.0 {
            let hex: Vec<String> =
                rgb.iter().map(|channel| to_hex(encode(*channel) * 255.0)).collect();
            return format!("#{}", hex.join(""));
        }
        scale = (scale - 0.02_f64).max(0.0);
    }
}

fn decode(channel: u8) -> f64 {
    let value = f64::from(channel) / 255.0;
    if value <= 0.040_45 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
}

fn encode(linear: f64) -> f64 {
    let value = linear.clamp(0.0, 1.0);
    if value <= 0.003_130_8 {
        value * 12.92
    } else {
        1.055_f64.mul_add(value.powf(1.0 / 2.4), -0.055)
    }
}

/// OKLab coordinates of an sRGB hex color (Ottosson, 2020).
fn oklab(hex: &str) -> [f64; 3] {
    let [red, green, blue] = <[u8; 3]>::from(rgb_triplet(hex)).map(decode);
    let cone = |weights: [f64; 3]| {
        weights[0].mul_add(red, weights[1].mul_add(green, weights[2] * blue)).cbrt()
    };
    let long = cone([0.412_221_470_8, 0.536_332_536_3, 0.051_445_992_9]);
    let medium = cone([0.211_903_498_2, 0.680_699_545_1, 0.107_396_956_6]);
    let short = cone([0.088_302_461_9, 0.281_718_837_6, 0.629_978_700_5]);
    let axis = |weights: [f64; 3]| {
        weights[0].mul_add(long, weights[1].mul_add(medium, weights[2] * short))
    };
    [
        axis([0.210_454_255_3, 0.793_617_785_0, -0.004_072_046_8]),
        axis([1.977_998_495_1, -2.428_592_205_0, 0.450_593_709_9]),
        axis([0.025_904_037_1, 0.782_771_766_2, -0.808_675_766_0]),
    ]
}

fn oklab_to_linear([lightness, green_red, blue_yellow]: [f64; 3]) -> [f64; 3] {
    let cone = |weights: [f64; 2]| {
        weights[0].mul_add(green_red, weights[1].mul_add(blue_yellow, lightness)).powi(3)
    };
    let long = cone([0.396_337_777_4, 0.215_803_757_3]);
    let medium = cone([-0.105_561_345_8, -0.063_854_172_8]);
    let short = cone([-0.089_484_177_5, -1.291_485_548_0]);
    let channel = |weights: [f64; 3]| {
        weights[0].mul_add(long, weights[1].mul_add(medium, weights[2] * short))
    };
    [
        channel([4.076_741_662_1, -3.307_711_591_3, 0.230_969_929_2]),
        channel([-1.268_438_004_6, 2.609_757_401_1, -0.341_319_396_5]),
        channel([-0.004_196_086_3, -0.703_418_614_7, 1.707_614_701_0]),
    ]
}

pub(crate) fn backdrop(hex: &str) -> String {
    let (red, green, blue) = rgb_triplet(hex);
    format!(
        "rgba({}, {}, {}, 0.62)",
        scaled_backdrop(red),
        scaled_backdrop(green),
        scaled_backdrop(blue)
    )
}

fn sorted_luminance(a: &str, b: &str) -> (f64, f64) {
    let first = luminance(a);
    let second = luminance(b);
    if first >= second { (first, second) } else { (second, first) }
}

fn luminance(hex: &str) -> f64 {
    let channels = <[u8; 3]>::from(rgb_triplet(hex)).map(|channel| {
        let value = f64::from(channel) / 255.0;
        if value <= 0.03928 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
    });

    channels[0].mul_add(0.2126, channels[1].mul_add(0.7152, 0.0722 * channels[2]))
}

fn to_hex(value: f64) -> String {
    let rounded = value.round().clamp(0.0, 255.0) as u8;
    format!("{rounded:02x}")
}

fn scaled_backdrop(channel: u8) -> u8 {
    (f64::from(channel) * 0.35).round() as u8
}

#[cfg(test)]
mod tests {
    use super::{contrast, ensure_contrast, flatten, mix_hex, oklab, readable, rgb_triplet_text};

    #[test]
    fn formats_rgb_triplets_like_css_variables_expect() {
        assert_eq!(rgb_triplet_text("#8250df"), "130, 80, 223");
    }

    #[test]
    fn readable_leaves_a_legible_color_exactly_as_written() {
        assert_eq!(readable("#1f2328", "#f6f8fa", 4.5), "#1f2328");
        assert_eq!(readable("#8250df", "#f6f8fa", 4.5), "#8250df");
    }

    #[test]
    fn readable_moves_lightness_and_keeps_the_hue() {
        // Ayu Light's constant yellow reads at 1.75:1 against its code surface.
        let fixed = readable("#f2ae49", "#f3f4f5", 4.5);
        assert!(contrast(&fixed, "#f3f4f5") >= 4.5, "{fixed}");
        let before = oklab("#f2ae49");
        let after = oklab(&fixed);
        let turn = (before[2].atan2(before[1]) - after[2].atan2(after[1])).abs().to_degrees();
        assert!(turn < 6.0, "hue moved {turn:.1} degrees to {fixed}");
        assert!(after[0] < before[0], "a light surface needs a darker color");

        // One Dark Pro's comment grey reads at 2.3:1 against its dark surface.
        let lifted = readable("#5c6370", "#282c34", 4.5);
        assert!(contrast(&lifted, "#282c34") >= 4.5, "{lifted}");
        assert!(oklab(&lifted)[0] > oklab("#5c6370")[0], "a dark surface needs a lighter color");
    }

    #[test]
    fn alpha_is_composited_before_it_is_measured() {
        assert_eq!(flatten("#000000", "#ffffff"), "#000000");
        assert_eq!(flatten("#00000080", "#ffffff"), "#808080");
    }

    #[test]
    fn mixes_resolve_to_the_color_css_would_compute() {
        assert_eq!(mix_hex("#000000", 50, "#ffffff"), "#808080");
        assert_eq!(mix_hex("#ff0000", 100, "#0000ff"), "#ff0000");
    }

    #[test]
    fn nudges_accents_until_they_clear_aa_contrast() {
        let color = ensure_contrast("#79b8ff", "#ffffff", 4.5);
        assert!(contrast(&color, "#ffffff") >= 4.5);
    }
}
