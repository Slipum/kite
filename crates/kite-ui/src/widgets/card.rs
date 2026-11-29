use eframe::egui::{CornerRadius, Frame, Margin, Stroke, Ui};

use crate::theme::Palette;

const MARGIN: i8 = 16;
/// Width of the margins and borders on both sides of a card, in points.
pub const CHROME: f32 = (MARGIN as f32 + 1.0) * 2.0;

/// A full-width rounded container with a border.
pub fn show<R>(ui: &mut Ui, p: &Palette, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(MARGIN))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui)
        })
        .inner
}
