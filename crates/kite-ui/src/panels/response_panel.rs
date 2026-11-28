use eframe::egui;
use kite_core::model::Response;

use crate::app::ResponseState;
use crate::response_view::{ResponseView, Tab};

pub fn show(ui: &mut egui::Ui, state: &mut ResponseState) {
    match state {
        ResponseState::Empty => {
            ui.weak("Send a request to see the response.");
        }
        ResponseState::Sending => {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Sending...");
            });
        }
        ResponseState::Failed(message) => {
            let color = ui.visuals().error_fg_color;
            ui.colored_label(color, message.as_str());
        }
        ResponseState::Done(view) => show_view(ui, view),
    }
}

fn show_view(ui: &mut egui::Ui, view: &mut ResponseView) {
    status_line(ui, view);
    ui.horizontal(|ui| {
        ui.selectable_value(&mut view.tab, Tab::Body, "Body");
        ui.selectable_value(&mut view.tab, Tab::Headers, "Headers");
        if view.tab == Tab::Body && view.pretty.is_some() {
            ui.checkbox(&mut view.show_pretty, "Pretty");
        }
    });
    match view.tab {
        Tab::Body => body_text(ui, view.displayed()),
        Tab::Headers => headers_table(ui, &view.response),
    }
}

fn status_line(ui: &mut egui::Ui, view: &ResponseView) {
    ui.horizontal(|ui| {
        let status = view.response.status;
        ui.colored_label(status_color(status), status.to_string());
        ui.label(format!("{} ms", view.response.elapsed.as_millis()));
        ui.label(view.size_label());
        if view.truncated {
            ui.weak("(body cut at 1 MB)");
        }
    });
}

fn status_color(status: u16) -> egui::Color32 {
    match status {
        200..=299 => egui::Color32::from_rgb(60, 170, 80),
        300..=399 => egui::Color32::from_rgb(70, 130, 210),
        _ => egui::Color32::from_rgb(210, 70, 70),
    }
}

fn body_text(ui: &mut egui::Ui, text: &str) {
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let mut shown = text;
            ui.add(
                egui::TextEdit::multiline(&mut shown)
                    .code_editor()
                    .desired_width(f32::INFINITY),
            );
        });
}

fn headers_table(ui: &mut egui::Ui, response: &Response) {
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Grid::new("response_headers")
                .striped(true)
                .show(ui, |ui| {
                    for header in &response.headers {
                        ui.label(header.name.as_str());
                        ui.label(header.value.as_str());
                        ui.end_row();
                    }
                });
        });
}
