use eframe::egui::{RichText, Ui};

use crate::theme::{Palette, semibold};

/// A small heading with an accent-colored icon, for a group of fields.
pub fn show(ui: &mut Ui, p: &Palette, icon: &str, title: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(RichText::new(icon).color(p.accent));
        ui.label(RichText::new(title).font(semibold(13.0)).color(p.text_weak));
    });
}
