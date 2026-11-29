use eframe::egui::{Ui, Vec2};

use super::card;
use crate::theme::Palette;

/// A card with a fixed outer size, so two panes can share a row exactly.
pub fn show(ui: &mut Ui, p: &Palette, size: Vec2, add_contents: impl FnOnce(&mut Ui)) {
    ui.allocate_ui(size, |ui| {
        card::show(ui, p, |ui| {
            ui.set_height((size.y - card::CHROME).max(0.0));
            add_contents(ui);
        });
    });
}
