use std::sync::Arc;

use eframe::egui::{Context, FontData, FontDefinitions, FontFamily, FontId};

const MEDIUM_BYTES: &[u8] = include_bytes!("../../../../assets/fonts/FiraSans-Medium.ttf");
const BOLD_BYTES: &[u8] = include_bytes!("../../../../assets/fonts/FiraSans-Bold.ttf");
const MEDIUM: &str = "fira-sans-medium";
const BOLD: &str = "fira-sans-bold";

/// Installs Fira Sans (Medium for text, Bold for headings and buttons) and
/// the Phosphor icon font as a fallback for icons.
pub fn install(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        MEDIUM.to_owned(),
        Arc::new(FontData::from_static(MEDIUM_BYTES)),
    );
    fonts
        .font_data
        .insert(BOLD.to_owned(), Arc::new(FontData::from_static(BOLD_BYTES)));
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, MEDIUM.to_owned());
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    add_bold_family(&mut fonts);
    ctx.set_fonts(fonts);
}

/// The bold family: bold first, then the same fallbacks as normal text
/// (so icons and emoji still work inside headings).
fn add_bold_family(fonts: &mut FontDefinitions) {
    let mut family = vec![BOLD.to_owned()];
    let fallbacks = &fonts.families[&FontFamily::Proportional];
    family.extend(
        fallbacks
            .iter()
            .filter(|name| name.as_str() != MEDIUM)
            .cloned(),
    );
    fonts.families.insert(bold_family(), family);
}

fn bold_family() -> FontFamily {
    FontFamily::Name(BOLD.into())
}

/// Font for headings, buttons and emphasis.
pub fn bold(size: f32) -> FontId {
    FontId::new(size, bold_family())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bold_family_starts_with_bold_and_keeps_fallbacks() {
        let mut fonts = FontDefinitions::default();
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, MEDIUM.to_owned());
        add_bold_family(&mut fonts);
        let family = &fonts.families[&bold_family()];
        assert_eq!(family[0], BOLD);
        assert!(family.len() > 1);
        assert!(!family.iter().any(|name| name == MEDIUM));
    }

    #[test]
    fn font_files_are_not_empty() {
        assert!(MEDIUM_BYTES.len() > 10_000 && BOLD_BYTES.len() > 10_000);
    }
}
