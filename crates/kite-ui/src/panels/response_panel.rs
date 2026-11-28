use eframe::egui::{Align, Grid, Layout, RichText, ScrollArea, TextEdit, Ui};
use kite_core::model::Response;

use crate::app::ResponseState;
use crate::icons;
use crate::response_view::{ResponseView, Tab};
use crate::theme::Palette;
use crate::theme::semantic::StatusClass;
use crate::widgets::chip;

pub fn show(ui: &mut Ui, p: &Palette, state: &mut ResponseState) {
    match state {
        ResponseState::Empty => empty_state(ui, p),
        ResponseState::Sending => {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Sending...");
            });
        }
        ResponseState::Failed(message) => {
            ui.label(RichText::new(format!("{}  {message}", icons::ERROR)).color(p.danger));
        }
        ResponseState::Done(view) => show_view(ui, p, view),
    }
}

fn empty_state(ui: &mut Ui, p: &Palette) {
    ui.vertical_centered(|ui| {
        ui.add_space(28.0);
        ui.label(RichText::new(icons::SEND).size(34.0).color(p.text_weak));
        ui.label(RichText::new("Send a request to see the response").color(p.text_weak));
        ui.add_space(28.0);
    });
}

fn show_view(ui: &mut Ui, p: &Palette, view: &mut ResponseView) {
    status_line(ui, p, view);
    ui.horizontal(|ui| {
        ui.selectable_value(&mut view.tab, Tab::Body, format!("{}  Body", icons::BODY));
        ui.selectable_value(
            &mut view.tab,
            Tab::Headers,
            format!("{}  Headers", icons::HEADERS),
        );
        if view.tab == Tab::Body && view.pretty.is_some() {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.checkbox(&mut view.show_pretty, format!("{}  Pretty", icons::PRETTY));
            });
        }
    });
    match view.tab {
        Tab::Body => body_text(ui, view.displayed()),
        Tab::Headers => headers_table(ui, &view.response),
    }
}

fn status_line(ui: &mut Ui, p: &Palette, view: &ResponseView) {
    ui.horizontal(|ui| {
        let status = view.response.status;
        let class = StatusClass::of(status);
        chip::show(ui, &format!("{}  {status}", class.icon()), class.color(p));
        let millis = view.response.elapsed.as_millis();
        chip::show(ui, &format!("{}  {millis} ms", icons::TIME), p.text_weak);
        chip::show(
            ui,
            &format!("{}  {}", icons::SIZE, view.size_label()),
            p.text_weak,
        );
        if view.truncated {
            chip::show(ui, "body cut at 1 MB", p.warning);
        }
    });
}

fn body_text(ui: &mut Ui, text: &str) {
    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let mut shown = text;
            ui.add(
                TextEdit::multiline(&mut shown)
                    .code_editor()
                    .desired_width(f32::INFINITY),
            );
        });
}

fn headers_table(ui: &mut Ui, response: &Response) {
    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            Grid::new("response_headers").striped(true).show(ui, |ui| {
                for header in &response.headers {
                    ui.label(header.name.as_str());
                    ui.label(header.value.as_str());
                    ui.end_row();
                }
            });
        });
}
