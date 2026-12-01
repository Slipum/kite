use eframe::egui::{RichText, ScrollArea, Ui};
use kite_core::model::BodyKind;

use super::options_panel;
use crate::icons;
use crate::options_form::OptionsForm;
use crate::request_form::{RequestForm, body_hint};
use crate::theme::Palette;
use crate::widgets::{inputs, kv_rows, tab_bar};

/// Tabs of the left pane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeftTab {
    Headers,
    Body,
    Options,
}

/// The left pane: headers, body, and network options.
pub fn show(
    ui: &mut Ui,
    p: &Palette,
    form: &mut RequestForm,
    options: &mut OptionsForm,
    autosave: &mut bool,
    tab: &mut LeftTab,
) {
    ui.vertical(|ui| {
        ui.set_width(ui.available_width());

        let tabs = [
            (LeftTab::Headers, headers_label(form)),
            (LeftTab::Body, format!("{}  Body", icons::BODY)),
            (LeftTab::Options, format!("{}  Options", icons::SETTINGS)),
        ];
        tab_bar::show(ui, p, tab, &tabs);
        ui.add_space(10.0);
        match tab {
            LeftTab::Headers => kv_rows::show(ui, p, &mut form.headers),
            LeftTab::Body => body_editor(ui, p, form),
            LeftTab::Options => options_panel::show(ui, p, options, autosave),
        }
    });
}

fn headers_label(form: &RequestForm) -> String {
    match form.headers.active_count() {
        0 => format!("{}  Headers", icons::HEADERS),
        count => format!("{}  Headers ({count})", icons::HEADERS),
    }
}

fn body_editor(ui: &mut Ui, p: &Palette, form: &mut RequestForm) {
    let kinds: Vec<(BodyKind, String)> = BodyKind::ALL
        .iter()
        .map(|kind| (*kind, kind.label().to_owned()))
        .collect();
    tab_bar::show(ui, p, &mut form.body_kind, &kinds);
    ui.add_space(10.0);
    if form.body_kind == BodyKind::None {
        ui.label(RichText::new("This request has no body.").color(p.text_weak));
        return;
    }
    let max_h = ui.available_height().max(0.0);
    ScrollArea::vertical()
        .id_salt("request_body_scroll")
        .max_height(max_h)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            inputs::code_editor(ui, &mut form.body, body_hint(form.body_kind), 14);
        });
}
