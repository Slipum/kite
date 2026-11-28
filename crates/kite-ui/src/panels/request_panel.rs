use eframe::egui;
use kite_core::model::{BodyKind, Method};

use crate::request_form::RequestForm;

/// What the user asked for in this frame.
pub enum Action {
    None,
    Send,
    Cancel,
}

/// Draws method, URL, headers and body. `sending` turns Send into Cancel.
pub fn show(ui: &mut egui::Ui, form: &mut RequestForm, sending: bool) -> Action {
    let action = top_row(ui, form, sending);
    ui.label("Headers (one per line: Name: value)");
    ui.add(
        egui::TextEdit::multiline(&mut form.headers_text)
            .desired_rows(3)
            .desired_width(f32::INFINITY),
    );
    body_section(ui, form);
    action
}

fn top_row(ui: &mut egui::Ui, form: &mut RequestForm, sending: bool) -> Action {
    ui.horizontal(|ui| {
        method_combo(ui, &mut form.method);
        let width = ui.available_width() - 80.0;
        let url = ui.add(
            egui::TextEdit::singleline(&mut form.url)
                .hint_text("http://localhost:8080/path")
                .desired_width(width),
        );
        let enter = url.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
        action_button(ui, sending, enter)
    })
    .inner
}

fn action_button(ui: &mut egui::Ui, sending: bool, enter_pressed: bool) -> Action {
    if sending {
        if ui.button("Cancel").clicked() {
            Action::Cancel
        } else {
            Action::None
        }
    } else if ui.button("Send").clicked() || enter_pressed {
        Action::Send
    } else {
        Action::None
    }
}

fn method_combo(ui: &mut egui::Ui, method: &mut Method) {
    egui::ComboBox::from_id_salt("method")
        .selected_text(method.as_str())
        .show_ui(ui, |ui| {
            for candidate in Method::ALL {
                ui.selectable_value(method, candidate, candidate.as_str());
            }
        });
}

fn body_section(ui: &mut egui::Ui, form: &mut RequestForm) {
    ui.horizontal(|ui| {
        ui.label("Body");
        egui::ComboBox::from_id_salt("body_kind")
            .selected_text(form.body_kind.label())
            .show_ui(ui, |ui| {
                for kind in BodyKind::ALL {
                    ui.selectable_value(&mut form.body_kind, kind, kind.label());
                }
            });
    });
    if form.body_kind != BodyKind::None {
        ui.add(
            egui::TextEdit::multiline(&mut form.body)
                .code_editor()
                .desired_rows(6)
                .desired_width(f32::INFINITY),
        );
    }
}
