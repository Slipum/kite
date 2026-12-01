use eframe::egui::{Color32, Context, Ui};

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
            bg: Color32::from_rgb(0x09, 0x0B, 0x0F),
            surface: Color32::from_rgb(0x12, 0x14, 0x18),
            surface_alt: Color32::from_rgb(0x1D, 0x1F, 0x24),
            border: Color32::from_rgb(0x2F, 0x31, 0x37),
            text: Color32::from_rgb(0xF0, 0xF2, 0xF6),
            text_weak: Color32::from_rgb(0xAB, 0xAE, 0xB6),
            accent: Color32::from_rgb(0xFF, 0x3A, 0x38),
            on_accent: Color32::from_rgb(0x1B, 0x06, 0x05),
            success: Color32::from_rgb(0x3C, 0xE0, 0x74),
            warning: Color32::from_rgb(0xFF, 0xC3, 0x1A),
            danger: Color32::from_rgb(0xFF, 0x68, 0x95),
            info: Color32::from_rgb(0x77, 0xBA, 0xFF),
            purple: Color32::from_rgb(0xD1, 0x98, 0xFF),
        }
    }

    pub const fn light() -> Self {
        Self {
            bg: Color32::from_rgb(0xF5, 0xF6, 0xF8),
            surface: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            surface_alt: Color32::from_rgb(0xED, 0xEF, 0xF3),
            border: Color32::from_rgb(0xD6, 0xD9, 0xE0),
            text: Color32::from_rgb(0x12, 0x16, 0x1F),
            text_weak: Color32::from_rgb(0x59, 0x5D, 0x69),
            accent: Color32::from_rgb(0xE1, 0x00, 0x16),
            on_accent: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            success: Color32::from_rgb(0x00, 0x81, 0x30),
            warning: Color32::from_rgb(0xAA, 0x65, 0x00),
            danger: Color32::from_rgb(0xC9, 0x23, 0x5B),
            info: Color32::from_rgb(0x02, 0x67, 0xC7),
            purple: Color32::from_rgb(0x7F, 0x36, 0xBC),
        }
    }

    /// The palette that matches the theme the `Ui` is drawn in.
    /// The palette for windows that are drawn from the `Context`, such as dialogs.
    pub fn of_ctx(ctx: &Context) -> Self {
        if ctx.style_of(ctx.theme()).visuals.dark_mode {
            Self::dark()
        } else {
            Self::light()
        }
    }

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
