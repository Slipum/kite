use eframe::egui::{Button, Color32, CornerRadius, Response, RichText, Ui, vec2};

use crate::theme::{Palette, semibold};

/// The main action: accent-colored, with an icon.
pub fn primary(ui: &mut Ui, p: &Palette, icon: &str, label: &str) -> Response {
    filled(ui, p.accent, p.on_accent, &format!("{icon}  {label}"))
}

/// A destructive or stopping action.
pub fn danger(ui: &mut Ui, p: &Palette, icon: &str, label: &str) -> Response {
    filled(ui, p.danger, p.on_accent, &format!("{icon}  {label}"))
}

fn filled(ui: &mut Ui, fill: Color32, text: Color32, label: &str) -> Response {
    let text = RichText::new(label).color(text).font(semibold(14.0));
    let button = Button::new(text)
        .fill(fill)
        .corner_radius(CornerRadius::same(8));
    ui.add(button.min_size(vec2(96.0, 32.0)))
}
