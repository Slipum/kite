use std::sync::Arc;

use eframe::egui::{Context, FontData, FontDefinitions, FontFamily, FontId};

const INTER_REGULAR: &[u8] = include_bytes!("../../../../assets/fonts/Inter-Regular.otf");
const INTER_SEMIBOLD: &[u8] = include_bytes!("../../../../assets/fonts/Inter-SemiBold.otf");
const REGULAR: &str = "inter";
const SEMIBOLD: &str = "inter-semibold";

/// Installs Inter (UI text), a semibold variant for headings, and the
/// Phosphor icon font as a fallback for icons.
pub fn install(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        REGULAR.to_owned(),
        Arc::new(FontData::from_static(INTER_REGULAR)),
    );
    fonts.font_data.insert(
        SEMIBOLD.to_owned(),
        Arc::new(FontData::from_static(INTER_SEMIBOLD)),
    );
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, REGULAR.to_owned());
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    add_semibold_family(&mut fonts);
    ctx.set_fonts(fonts);
}

/// The semibold family: semibold first, then the same fallbacks as normal text
/// (so icons and emoji still work inside headings).
fn add_semibold_family(fonts: &mut FontDefinitions) {
    let mut family = vec![SEMIBOLD.to_owned()];
    let fallbacks = &fonts.families[&FontFamily::Proportional];
    family.extend(
        fallbacks
            .iter()
            .filter(|name| name.as_str() != REGULAR)
            .cloned(),
    );
    fonts.families.insert(semibold_family(), family);
}

fn semibold_family() -> FontFamily {
    FontFamily::Name(SEMIBOLD.into())
}

/// Font for headings and emphasis.
pub fn semibold(size: f32) -> FontId {
    FontId::new(size, semibold_family())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semibold_family_starts_with_semibold_and_keeps_fallbacks() {
        let mut fonts = FontDefinitions::default();
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, REGULAR.to_owned());
        add_semibold_family(&mut fonts);
        let family = &fonts.families[&semibold_family()];
        assert_eq!(family[0], SEMIBOLD);
        assert!(family.len() > 1);
        assert!(!family.iter().any(|name| name == REGULAR));
    }

    #[test]
    fn font_files_are_not_empty() {
        assert!(INTER_REGULAR.len() > 10_000 && INTER_SEMIBOLD.len() > 10_000);
    }
}
