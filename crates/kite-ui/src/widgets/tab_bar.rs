use eframe::egui::{Button, Color32, CornerRadius, RichText, Stroke, Ui};

use crate::theme::{Palette, bold};

/// A row of pill-shaped tabs. The selected one is raised and bold.
/// Works for any small `Copy` value: an enum of tabs, a body kind, and so on.
pub fn show<T: Copy + PartialEq>(ui: &mut Ui, p: &Palette, current: &mut T, items: &[(T, String)]) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for (value, label) in items {
            if tab(ui, p, *current == *value, label) {
                *current = *value;
            }
        }
    });
}

fn tab(ui: &mut Ui, p: &Palette, selected: bool, label: &str) -> bool {
    let color = if selected { p.text } else { p.text_weak };
    let text = RichText::new(label).color(color).font(bold(15.5));
    let (fill, stroke) = if selected {
        (p.surface_alt, Stroke::new(1.0, p.border))
    } else {
        (Color32::TRANSPARENT, Stroke::NONE)
    };
    let button = Button::new(text)
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(10));
    ui.add(button).clicked()
}
