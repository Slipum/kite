use eframe::egui::{Color32, CornerRadius, Frame, Margin, RichText, Ui};

use crate::theme::bold;

/// A small rounded label tinted with `color`, such as a status badge.
pub fn show(ui: &mut Ui, text: &str, color: Color32) {
    Frame::new()
        .fill(color.gamma_multiply(0.16))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(text).color(color).font(bold(14.0)));
        });
}
