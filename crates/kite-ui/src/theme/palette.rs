use eframe::egui::{Color32, Ui};

/// Every color of the app. Values come from `scripts/design/palette.py`;
/// keep both in sync. See `docs/DESIGN.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// Window background.
    pub bg: Color32,
    /// Cards and popups.
    pub surface: Color32,
    /// Hovered and pressed surfaces, buttons.
    pub surface_alt: Color32,
    pub border: Color32,
    pub text: Color32,
    pub text_weak: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    /// Text and icons on top of `accent`.
    pub on_accent: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
    pub info: Color32,
    pub purple: Color32,
}

impl Palette {
    pub const fn dark() -> Self {
        Self {
            bg: Color32::from_rgb(0x0A, 0x0F, 0x13),
            surface: Color32::from_rgb(0x13, 0x18, 0x1D),
            surface_alt: Color32::from_rgb(0x1F, 0x23, 0x29),
            border: Color32::from_rgb(0x31, 0x36, 0x3B),
            text: Color32::from_rgb(0xEB, 0xEF, 0xF2),
            text_weak: Color32::from_rgb(0xA2, 0xA8, 0xAF),
            accent: Color32::from_rgb(0x41, 0xC9, 0xEE),
            accent_hover: Color32::from_rgb(0x67, 0xDC, 0xFE),
            on_accent: Color32::from_rgb(0x05, 0x16, 0x1F),
            success: Color32::from_rgb(0x67, 0xD2, 0x83),
            warning: Color32::from_rgb(0xF1, 0xBF, 0x4E),
            danger: Color32::from_rgb(0xFD, 0x73, 0x6D),
            info: Color32::from_rgb(0x84, 0xB2, 0xFD),
            purple: Color32::from_rgb(0xBE, 0x9D, 0xF7),
        }
    }

    pub const fn light() -> Self {
        Self {
            bg: Color32::from_rgb(0xF4, 0xF7, 0xFA),
            surface: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            surface_alt: Color32::from_rgb(0xED, 0xF1, 0xF5),
            border: Color32::from_rgb(0xD4, 0xDA, 0xE0),
            text: Color32::from_rgb(0x14, 0x1B, 0x24),
            text_weak: Color32::from_rgb(0x55, 0x5F, 0x69),
            accent: Color32::from_rgb(0x00, 0x7F, 0xA6),
            accent_hover: Color32::from_rgb(0x00, 0x6C, 0x91),
            on_accent: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            success: Color32::from_rgb(0x1D, 0x7D, 0x3E),
            warning: Color32::from_rgb(0x9D, 0x63, 0x00),
            danger: Color32::from_rgb(0xC9, 0x2F, 0x33),
            info: Color32::from_rgb(0x30, 0x65, 0xBE),
            purple: Color32::from_rgb(0x74, 0x44, 0xB4),
        }
    }

    /// The palette that matches the theme the `Ui` is drawn in.
    pub fn of(ui: &Ui) -> Self {
        if ui.visuals().dark_mode {
            Self::dark()
        } else {
            Self::light()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::contrast::contrast_ratio;

    fn check(p: &Palette) {
        let ratio = contrast_ratio;
        assert!(ratio(p.text, p.bg) >= 7.0, "text on bg");
        assert!(ratio(p.text, p.surface) >= 7.0, "text on surface");
        assert!(ratio(p.text_weak, p.surface) >= 4.5, "weak text on surface");
        assert!(ratio(p.on_accent, p.accent) >= 4.5, "text on accent");
        assert!(ratio(p.on_accent, p.danger) >= 4.5, "text on danger");
        for (name, color) in [
            ("accent", p.accent),
            ("success", p.success),
            ("warning", p.warning),
        ] {
            assert!(ratio(color, p.surface) >= 3.0, "{name} on surface");
        }
        for (name, color) in [("danger", p.danger), ("info", p.info), ("purple", p.purple)] {
            assert!(ratio(color, p.surface) >= 3.0, "{name} on surface");
        }
    }

    #[test]
    fn dark_palette_is_readable() {
        check(&Palette::dark());
    }

    #[test]
    fn light_palette_is_readable() {
        check(&Palette::light());
    }

    #[test]
    fn dark_and_light_differ() {
        assert_ne!(Palette::dark(), Palette::light());
    }
}
