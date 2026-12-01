//! Drawing of the main window: request bar, sidebar, tabs, request and response panes.

use eframe::egui::{Ui, vec2};

use super::KiteApp;
use crate::panels::top_bar::{self, BarOutput, EnvPicker};
use crate::panels::{request_panel, response_panel, sidebar, tabs_bar};
use crate::settings::Settings;
use crate::split::{self, SPLITTER_WIDTH};
use crate::theme::Palette;
use crate::widgets::{card, divider, pane};

impl KiteApp {
    /// The request bar across the whole window.
    pub(super) fn draw_top_bar(&mut self, ui: &mut Ui, p: &Palette) -> BarOutput {
        let names = self.env.names();
        let picker = EnvPicker {
            names: &names,
            active: self.env.active.as_deref(),
            enabled: self.project.opened.is_some(),
        };
        let tab = self.tabs.current_mut();
        let sending = tab.is_sending();
        let logo = &self.logo;
        card::show(ui, p, |ui| {
            top_bar::show(ui, p, logo, &mut tab.form, sending, &picker)
        })
    }

    /// Sidebar on the left, request tabs and the two panes on the right.
    pub(super) fn draw_body(&mut self, ui: &mut Ui, p: &Palette) {
        let available = ui.available_size();
        let spacing = ui.spacing().item_spacing.x;
        let sidebar_width = split::sidebar_width(available.x, self.settings.sidebar_width);
        let main_width = (available.x - sidebar_width - SPLITTER_WIDTH - spacing * 2.0).max(0.0);
        ui.horizontal_top(|ui| {
            pane::show(ui, p, vec2(sidebar_width, available.y), |ui| {
                ui.vertical(|ui| {
                    self.draw_sidebar(ui, p);
                });
            });
            let drag = divider::show(ui, p, available.y);
            if drag.delta != 0.0 {
                self.settings.sidebar_width = sidebar_width + drag.delta;
            }
            if drag.double_clicked {
                self.settings.sidebar_width = Settings::default().sidebar_width;
            }
            ui.allocate_ui(vec2(main_width, available.y), |ui| {
                ui.vertical(|ui| {
                    self.draw_main(ui, p);
                });
            });
        });
    }

    fn draw_sidebar(&mut self, ui: &mut Ui, p: &Palette) {
        let active = self.tabs.current().path.clone();
        let events = sidebar::show(ui, p, &self.project, active.as_deref());
        for event in events {
            self.handle_sidebar(event);
        }
    }

    fn draw_main(&mut self, ui: &mut Ui, p: &Palette) {
        if let Some(event) = tabs_bar::show(ui, p, &self.tabs) {
            self.handle_tab_event(event);
        }
        self.draw_panes(ui, p);
    }

    /// Request on the left, response on the right, with a draggable divider.
    fn draw_panes(&mut self, ui: &mut Ui, p: &Palette) {
        let available = ui.available_size();
        let spacing = ui.spacing().item_spacing.x;
        let usable = (available.x - SPLITTER_WIDTH - spacing * 2.0).max(0.0);
        let widths = split::widths(usable, self.settings.split_ratio);
        let height = available.y.max(0.0);
        let tab = self.tabs.current_mut();
        ui.horizontal_top(|ui| {
            pane::show(ui, p, vec2(widths.left, height), |ui| {
                ui.vertical(|ui| {
                    let (options, autosave) = (&mut self.options, &mut self.settings.autosave);
                    request_panel::show(ui, p, &mut tab.form, options, autosave, &mut tab.left_tab);
                });
            });
            let drag = divider::show(ui, p, height);
            if drag.delta != 0.0 {
                self.settings.split_ratio = split::dragged_ratio(usable, widths.left, drag.delta);
            }
            if drag.double_clicked {
                self.settings.split_ratio = 0.5;
            }
            pane::show(ui, p, vec2(widths.right, height), |ui| {
                ui.vertical(|ui| {
                    response_panel::show(ui, p, &mut tab.state);
                });
            });
        });
    }
}
