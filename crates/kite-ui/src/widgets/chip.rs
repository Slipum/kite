use eframe::egui::Color32;
use eframe::egui::{CornerRadius, Frame, Margin, RichText, Ui};

/// A small rounded label tinted with `color`, such as a status badge.
pub fn show(ui: &mut Ui, text: &str, color: Color32) {
    Frame::new()
        .fill(color.gamma_multiply(0.16))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).color(color).size(12.5));
        });
}
