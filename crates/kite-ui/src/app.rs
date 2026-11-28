use eframe::egui::{self, CentralPanel, Frame, Margin};
use kite_net::NetError;

use crate::assets;
use crate::options_form::OptionsForm;
use crate::panels::request_panel::{self, Action};
use crate::panels::{header_panel, options_panel, response_panel};
use crate::request_form::RequestForm;
use crate::response_view::{MAX_SHOWN_BYTES, ResponseView};
use crate::theme::Palette;
use crate::widgets::card;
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

    fn draw(&mut self, ui: &mut egui::Ui) {
        let p = Palette::of(ui);
        header_panel::show(ui, &p, &self.logo);
        let sending = self.job.is_some();
        let action = card::show(ui, &p, |ui| {
            request_panel::show(ui, &p, &mut self.form, sending)
        });
        options_panel::show(ui, &p, &mut self.options);
        card::show(ui, &p, |ui| response_panel::show(ui, &p, &mut self.state));
        match action {
            Action::Send => self.send(&ui.ctx().clone()),
            Action::Cancel => self.cancel(),
            Action::None => {}
        }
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
