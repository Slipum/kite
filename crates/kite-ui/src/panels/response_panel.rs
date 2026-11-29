use eframe::egui::scroll_area::ScrollBarVisibility;
use eframe::egui::{Align, Grid, Layout, RichText, ScrollArea, Ui};
use kite_core::model::Response;

use crate::app::ResponseState;
use crate::icons;
use crate::response_view::{ResponseView, Tab};
use crate::theme::semantic::StatusClass;
use crate::theme::{Palette, bold};
use crate::widgets::{chip, inputs, tab_bar};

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
            ui.label(
                RichText::new(format!("{}  {message}", icons::ERROR))
                    .color(p.danger)
                    .font(bold(16.0)),
            );
        }
        ResponseState::Done(view) => show_view(ui, p, view),
    }
}

fn empty_state(ui: &mut Ui, p: &Palette) {
    ui.vertical_centered(|ui| {
        ui.add_space(56.0);
        ui.label(RichText::new(icons::SEND).size(44.0).color(p.accent));
        ui.label(RichText::new("Send a request").font(bold(19.0)));
        ui.label(RichText::new("The response will appear here.").color(p.text_weak));
    });
}

fn show_view(ui: &mut Ui, p: &Palette, view: &mut ResponseView) {
    ui.vertical(|ui| {
        ui.set_width(ui.available_width());
        status_line(ui, p, view);
        ui.add_space(8.0);
        tab_row(ui, p, view);
        ui.add_space(10.0);
        match view.tab {
            Tab::Body => body_text(ui, view.displayed()),
            Tab::Headers => headers_table(ui, p, &view.response),
        }
    });
}

/// Body / Headers tabs on the left, the Pretty switch on the right.
fn tab_row(ui: &mut Ui, p: &Palette, view: &mut ResponseView) {
    let count = view.response.headers.len();
    let tabs = [
        (Tab::Body, format!("{}  Body", icons::BODY)),
        (
            Tab::Headers,
            format!("{}  Headers ({count})", icons::HEADERS),
        ),
    ];
    ui.horizontal(|ui| {
        ui.set_width(ui.available_width());
        tab_bar::show(ui, p, &mut view.tab, &tabs);
        if view.tab == Tab::Body && view.pretty.is_some() {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.checkbox(&mut view.show_pretty, format!("{}  Pretty", icons::PRETTY));
            });
        }
    });
}

fn status_line(ui: &mut Ui, p: &Palette, view: &ResponseView) {
    ui.horizontal_wrapped(|ui| {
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
    let max_h = ui.available_height().max(0.0);
    ScrollArea::vertical()
        .id_salt("response_body_scroll")
        .max_height(max_h)
        .scroll_bar_visibility(ScrollBarVisibility::AlwaysVisible)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            inputs::read_only(ui, text);
        });
}

fn headers_table(ui: &mut Ui, p: &Palette, response: &Response) {
    let max_h = ui.available_height().max(0.0);
    ScrollArea::vertical()
        .id_salt("response_headers_scroll")
        .max_height(max_h)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            Grid::new("response_headers")
                .striped(true)
                .spacing([20.0, 10.0])
                .show(ui, |ui| {
                    for header in &response.headers {
                        ui.label(
                            RichText::new(header.name.as_str())
                                .font(bold(15.0))
                                .color(p.text_weak),
                        );
                        ui.label(header.value.as_str());
                        ui.end_row();
                    }
                });
        });
}
