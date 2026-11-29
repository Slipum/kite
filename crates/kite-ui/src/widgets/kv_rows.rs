use eframe::egui::{ScrollArea, Ui};

use super::{buttons, inputs};
use crate::headers_form::{HeaderRow, HeadersForm};
use crate::icons;
use crate::theme::Palette;

/// The headers editor: one row per header with a switch, a key field,
/// a value field, and a delete button. A blank row is always kept at the end.
pub fn show(ui: &mut Ui, p: &Palette, headers: &mut HeadersForm) {
    let mut remove = None;
    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for (index, row) in headers.rows.iter_mut().enumerate() {
                let deleted = ui.push_id(index, |ui| draw_row(ui, p, row)).inner;
                if deleted {
                    remove = Some(index);
                }
            }
        });
    if let Some(index) = remove {
        headers.remove(index);
    }
    headers.ensure_trailing_row();
}

/// Draws one row. Returns true when its delete button was pressed.
fn draw_row(ui: &mut Ui, p: &Palette, row: &mut HeaderRow) -> bool {
    ui.horizontal(|ui| {
        let spacing = ui.spacing().item_spacing.x;
        let field_width = ((ui.available_width() - 76.0 - 3.0 * spacing) / 2.0).max(90.0);
        ui.checkbox(&mut row.enabled, "");
        let color = if row.enabled { p.text } else { p.text_weak };
        inputs::single_tinted(ui, &mut row.key, "Key", field_width, color);
        inputs::single_tinted(ui, &mut row.value, "Value", field_width, color);
        if row.is_blank() {
            ui.add_space(36.0);
            false
        } else {
            buttons::icon(ui, p.text_weak, icons::TRASH).clicked()
        }
    })
    .inner
}
