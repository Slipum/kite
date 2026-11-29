use eframe::egui::{self, CentralPanel, Frame, Margin, vec2};
use kite_net::NetError;

use crate::assets;
use crate::options_form::OptionsForm;
use crate::panels::request_panel::{self, LeftTab};
use crate::panels::response_panel;
use crate::panels::top_bar::{self, Action};
use crate::request_form::RequestForm;
use crate::response_view::{MAX_SHOWN_BYTES, ResponseView};
use crate::theme::Palette;
use crate::widgets::{card, pane};
use crate::worker::{Job, Worker};

/// What the response area shows.
pub enum ResponseState {
    Empty,
    Sending,
    Done(Box<ResponseView>),
    Failed(String),
}

pub struct KiteApp {
    worker: Worker,
    form: RequestForm,
    options: OptionsForm,
    left_tab: LeftTab,
    job: Option<Job>,
    state: ResponseState,
    logo: egui::TextureHandle,
}

impl KiteApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            worker: Worker::new(),
            form: RequestForm::default(),
            options: OptionsForm::default(),
            left_tab: LeftTab::Headers,
            job: None,
            state: ResponseState::Empty,
            logo: assets::logo_texture(&cc.egui_ctx),
        }
    }

    /// Takes the result of a finished request, if any.
    fn poll_job(&mut self) {
        let Some(outcome) = self.job.as_ref().and_then(Job::poll) else {
            return;
        };
        self.job = None;
        self.state = match outcome {
            Ok(response) => {
                ResponseState::Done(Box::new(ResponseView::new(response, MAX_SHOWN_BYTES)))
            }
            Err(error) => ResponseState::Failed(error.to_string()),
        };
    }

    fn send(&mut self, ctx: &egui::Context) {
        let request = self.form.to_request();
        match self.worker.start(ctx, &self.options.to_options(), request) {
            Ok(job) => {
                self.job = Some(job);
                self.state = ResponseState::Sending;
            }
            Err(error) => self.state = ResponseState::Failed(error.to_string()),
        }
    }

    fn cancel(&mut self) {
        if let Some(job) = self.job.take() {
            job.cancel.cancel();
        }
        self.state = ResponseState::Failed(NetError::Cancelled.to_string());
    }

    /// Request bar on top, then two equal panes: request on the left, response on the right.
    fn draw(&mut self, ui: &mut egui::Ui) {
        let p = Palette::of(ui);
        let sending = self.job.is_some();
        let action = card::show(ui, &p, |ui| {
            top_bar::show(ui, &p, &self.logo, &mut self.form, sending)
        });
        self.draw_panes(ui, &p);
        match action {
            Action::Send => self.send(&ui.ctx().clone()),
            Action::Cancel => self.cancel(),
            Action::None => {}
        }
    }

    fn draw_panes(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let available = ui.available_size();
        let gap = ui.spacing().item_spacing.x;
        let size = vec2(((available.x - gap) / 2.0).floor(), available.y.max(240.0));
        ui.horizontal_top(|ui| {
            pane::show(ui, p, size, |ui| {
                request_panel::show(ui, p, &mut self.form, &mut self.options, &mut self.left_tab);
            });
            pane::show(ui, p, size, |ui| {
                response_panel::show(ui, p, &mut self.state);
            });
        });
    }
}

impl eframe::App for KiteApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_job();
        let frame = Frame::new()
            .fill(ui.visuals().panel_fill)
            .inner_margin(Margin::same(16));
        CentralPanel::default()
            .frame(frame)
            .show(ui, |ui| self.draw(ui));
    }
}
