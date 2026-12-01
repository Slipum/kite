use eframe::egui::{Align2, Context, Key, RichText, Ui, Window};

use crate::dialog::Dialog;
use crate::theme::Palette;
use crate::widgets::{buttons, inputs};

/// What the user chose in a dialog this frame.
pub enum Outcome {
    None,
    Confirm,
    Cancel,
}

/// Shows the dialog as a centered window.
pub fn show(ctx: &Context, p: &Palette, dialog: &mut Dialog) -> Outcome {
    let mut outcome = Outcome::None;
    Window::new(dialog.title())
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| outcome = content(ui, p, dialog));
    outcome
}

fn content(ui: &mut Ui, p: &Palette, dialog: &mut Dialog) -> Outcome {
    ui.set_min_width(360.0);
    ui.label(dialog.message());
    let mut enter = false;
    if dialog.wants_input() {
        let width = ui.available_width();
        let field = inputs::single(ui, &mut dialog.input, "", width);
        if !dialog.focused {
            field.request_focus();
            dialog.focused = true;
        }
        enter = field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
    }
    if let Some(error) = &dialog.error {
        ui.label(RichText::new(error).color(p.danger));
    }
    buttons_row(ui, p, dialog, enter)
}

fn buttons_row(ui: &mut Ui, p: &Palette, dialog: &Dialog, enter: bool) -> Outcome {
    let mut outcome = Outcome::None;
    ui.horizontal(|ui| {
        let label = dialog.confirm_label();
        let confirmed = if dialog.is_destructive() {
            buttons::danger(ui, p, "", label).clicked()
        } else {
            buttons::primary(ui, p, "", label).clicked()
        };
        if confirmed || enter {
            outcome = Outcome::Confirm;
        }
        if buttons::secondary(ui, p, "", "Cancel").clicked()
            || ui.input(|i| i.key_pressed(Key::Escape))
        {
            outcome = Outcome::Cancel;
        }
    });
    outcome
}
