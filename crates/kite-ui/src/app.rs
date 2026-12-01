mod dialog_actions;
mod layout;
mod project_actions;
mod tab_actions;

use eframe::egui::{self, CentralPanel, Frame, Key, KeyboardShortcut, Margin, Modifiers};

use crate::assets;
use crate::dialog::Dialog;
use crate::env_state::EnvState;
use crate::options_form::OptionsForm;
use crate::panels::top_bar::{Action, BarOutput, EnvEvent};
use crate::project_state::ProjectState;
use crate::settings::Settings;
use crate::tabs::Tabs;
use crate::theme::Palette;
use crate::worker::Worker;

pub struct KiteApp {
    worker: Worker,
    tabs: Tabs,
    options: OptionsForm,
    project: ProjectState,
    env: EnvState,
    dialog: Option<Dialog>,
    settings: Settings,
    logo: egui::TextureHandle,
}

impl KiteApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut app = Self {
            worker: Worker::new(),
            tabs: Tabs::default(),
            options: OptionsForm::default(),
            project: ProjectState::default(),
            env: EnvState::default(),
            dialog: None,
            settings: Settings::load(cc.storage),
            logo: assets::logo_texture(&cc.egui_ctx),
        };
        app.reopen_last_project();
        app
    }

    /// Ctrl/Cmd+S saves, +T opens a new tab, +W closes the current one.
    fn shortcuts(&mut self, ui: &mut egui::Ui) {
        let save = KeyboardShortcut::new(Modifiers::COMMAND, Key::S);
        let new_tab = KeyboardShortcut::new(Modifiers::COMMAND, Key::T);
        let close = KeyboardShortcut::new(Modifiers::COMMAND, Key::W);
        if ui.input_mut(|input| input.consume_shortcut(&save)) {
            self.save_current();
        }
        if ui.input_mut(|input| input.consume_shortcut(&new_tab)) {
            self.tabs.new_tab();
        }
        if ui.input_mut(|input| input.consume_shortcut(&close)) {
            self.request_close(self.tabs.active);
        }
    }

    fn draw(&mut self, ui: &mut egui::Ui) {
        let p = Palette::of(ui);
        let bar = self.draw_top_bar(ui, &p);
        self.draw_body(ui, &p);
        self.apply_bar(&ui.ctx().clone(), bar);
    }

    /// Sends or cancels the current request; switches or manages environments.
    fn apply_bar(&mut self, ctx: &egui::Context, bar: BarOutput) {
        match bar.action {
            Action::Send => {
                let vars = self.env.variables();
                let options = self.options.to_options();
                self.tabs
                    .current_mut()
                    .start(&self.worker, ctx, &options, &vars);
            }
            Action::Cancel => self.tabs.current_mut().cancel(),
            Action::None => {}
        }
        match bar.env {
            Some(EnvEvent::Select(name)) => self.select_env(name),
            Some(EnvEvent::Manage) => self.env.window_open = true,
            None => {}
        }
    }
}

impl eframe::App for KiteApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_tabs();
        self.shortcuts(ui);
        self.autosave(ui.ctx());
        let frame = Frame::new()
            .fill(ui.visuals().panel_fill)
            .inner_margin(Margin::same(16));
        CentralPanel::default()
            .frame(frame)
            .show(ui, |ui| self.draw(ui));
        self.draw_windows(&ui.ctx().clone());
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.settings.save(storage);
    }
}
