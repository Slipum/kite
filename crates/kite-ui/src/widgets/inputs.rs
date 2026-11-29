//! Text fields with comfortable inner padding.

use eframe::egui::{Color32, Margin, Response, TextEdit, Ui};

/// Space between the border of a field and its text.
fn padding() -> Margin {
    Margin::symmetric(14, 11)
}

/// A one-line field of the given width.
pub fn single(ui: &mut Ui, text: &mut String, hint: &str, width: f32) -> Response {
    ui.add(
        TextEdit::singleline(text)
            .hint_text(hint)
            .margin(padding())
            .desired_width(width),
    )
}

/// Like [`single`], with the text drawn in `color` (for disabled rows).
pub fn single_tinted(
    ui: &mut Ui,
    text: &mut String,
    hint: &str,
    width: f32,
    color: Color32,
) -> Response {
    let edit = TextEdit::singleline(text).hint_text(hint).margin(padding());
    ui.add(edit.desired_width(width).text_color(color))
}

/// A multi-line code editor that fills the available width.
pub fn code_editor(ui: &mut Ui, text: &mut String, hint: &str, rows: usize) -> Response {
    let edit = TextEdit::multiline(text)
        .code_editor()
        .hint_text(hint)
        .margin(padding());
    ui.add(edit.desired_rows(rows).desired_width(f32::INFINITY))
}

/// Selectable, read-only monospace text, for responses.
pub fn read_only(ui: &mut Ui, text: &str) -> Response {
    let mut shown = text;
    let edit = TextEdit::multiline(&mut shown)
        .code_editor()
        .margin(padding());
    ui.add(edit.desired_width(f32::INFINITY))
}
