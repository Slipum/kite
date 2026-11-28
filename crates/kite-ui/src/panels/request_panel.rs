use eframe::egui::{ComboBox, Key, RichText, TextEdit, Ui};
use kite_core::model::{BodyKind, Method};

use crate::icons;
use crate::request_form::RequestForm;
use crate::theme::semantic::method_color;
use crate::theme::{Palette, semibold};
use crate::widgets::{buttons, section_title};

/// What the user asked for in this frame.
pub enum Action {
    None,
    Send,
    Cancel,
}

/// Draws method, URL, headers and body. `sending` turns Send into Cancel.
pub fn show(ui: &mut Ui, p: &Palette, form: &mut RequestForm, sending: bool) -> Action {
    let action = top_row(ui, p, form, sending);
    section_title::show(ui, p, icons::HEADERS, "Headers (one per line: Name: value)");
    ui.add(
        TextEdit::multiline(&mut form.headers_text)
            .desired_rows(3)
            .desired_width(f32::INFINITY),
    );
    body_section(ui, p, form);
    action
}

fn top_row(ui: &mut Ui, p: &Palette, form: &mut RequestForm, sending: bool) -> Action {
    ui.horizontal(|ui| {
        method_combo(ui, p, &mut form.method);
        let width = ui.available_width() - 124.0;
        let url = ui.add(
            TextEdit::singleline(&mut form.url)
                .hint_text("http://localhost:8080/path")
                .desired_width(width),
        );
        let enter = url.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
        action_button(ui, p, sending, enter)
    })
    .inner
}

fn action_button(ui: &mut Ui, p: &Palette, sending: bool, enter_pressed: bool) -> Action {
    if sending {
        if buttons::danger(ui, p, icons::STOP, "Cancel").clicked() {
            return Action::Cancel;
        }
    } else if buttons::primary(ui, p, icons::SEND, "Send").clicked() || enter_pressed {
        return Action::Send;
    }
    Action::None
}

fn method_combo(ui: &mut Ui, p: &Palette, method: &mut Method) {
    let selected = RichText::new(method.as_str())
        .color(method_color(*method, p))
        .font(semibold(14.0));
    ComboBox::from_id_salt("method")
        .selected_text(selected)
        .width(100.0)
        .show_ui(ui, |ui| {
            for candidate in Method::ALL {
                let label = RichText::new(candidate.as_str()).color(method_color(candidate, p));
                ui.selectable_value(method, candidate, label);
            }
        });
}

fn body_section(ui: &mut Ui, p: &Palette, form: &mut RequestForm) {
    section_title::show(ui, p, icons::BODY, "Body");
    ComboBox::from_id_salt("body_kind")
        .selected_text(form.body_kind.label())
        .show_ui(ui, |ui| {
            for kind in BodyKind::ALL {
                ui.selectable_value(&mut form.body_kind, kind, kind.label());
            }
        });
    if form.body_kind != BodyKind::None {
        ui.add(
            TextEdit::multiline(&mut form.body)
                .code_editor()
                .desired_rows(6)
                .desired_width(f32::INFINITY),
        );
    }
}
