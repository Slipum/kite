use eframe::egui::{Button, Color32, CornerRadius, Response, RichText, Stroke, Ui, vec2};

use crate::theme::{Palette, bold};

/// The main action: bright accent fill, with an icon.
pub fn primary(ui: &mut Ui, p: &Palette, icon: &str, label: &str) -> Response {
    let text = RichText::new(format!("{icon}  {label}"))
        .color(p.on_accent)
        .font(bold(16.0));
    let button = Button::new(text)
        .fill(p.accent)
        .corner_radius(CornerRadius::same(10));
    ui.add(button.min_size(vec2(116.0, 42.0)))
}

/// A quiet action next to a primary one, such as Cancel.
pub fn secondary(ui: &mut Ui, p: &Palette, icon: &str, label: &str) -> Response {
    let text = RichText::new(format!("{icon}  {label}"))
        .color(p.text)
        .font(bold(16.0));
    let button = Button::new(text)
        .fill(p.surface_alt)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(10));
    ui.add(button.min_size(vec2(116.0, 42.0)))
}

/// An icon-only button without a frame, for row actions.
pub fn icon(ui: &mut Ui, color: Color32, glyph: &str) -> Response {
    let text = RichText::new(glyph).color(color).size(18.0);
    ui.add(Button::new(text).frame(false).min_size(vec2(36.0, 36.0)))
}

/// A small icon-only button, for tab close buttons and similar tight spots.
pub fn compact_icon(ui: &mut Ui, color: Color32, glyph: &str) -> Response {
    let text = RichText::new(glyph).color(color).size(14.0);
    ui.add(Button::new(text).frame(false).min_size(vec2(24.0, 24.0)))
}

/// A destructive action such as Delete: rose fill, with an icon.
pub fn danger(ui: &mut Ui, p: &Palette, icon: &str, label: &str) -> Response {
    let text = RichText::new(format!("{icon}  {label}"))
        .color(p.on_accent)
        .font(bold(16.0));
    let button = Button::new(text)
        .fill(p.danger)
        .corner_radius(CornerRadius::same(10));
    ui.add(button.min_size(vec2(116.0, 42.0)))
}
