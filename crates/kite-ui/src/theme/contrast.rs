//! WCAG contrast ratio. Used by tests to keep the palette readable.

use eframe::egui::Color32;

fn channel(value: u8) -> f64 {
    let c = f64::from(value) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn luminance(color: Color32) -> f64 {
    0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
}

/// Contrast between two colors, from 1.0 (identical) to 21.0 (black on white).
pub fn contrast_ratio(a: Color32, b: Color32) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    let (high, low) = if la > lb { (la, lb) } else { (lb, la) };
    (high + 0.05) / (low + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn black_on_white_is_21() {
        let ratio = contrast_ratio(Color32::BLACK, Color32::WHITE);
        assert!((ratio - 21.0).abs() < 0.01, "{ratio}");
    }

    #[test]
    fn same_color_is_1() {
        let ratio = contrast_ratio(Color32::GRAY, Color32::GRAY);
        assert!((ratio - 1.0).abs() < 1e-9);
    }

    #[test]
    fn order_does_not_matter() {
        let (a, b) = (
            Color32::from_rgb(10, 20, 30),
            Color32::from_rgb(200, 210, 220),
        );
        assert!((contrast_ratio(a, b) - contrast_ratio(b, a)).abs() < 1e-9);
    }
}
