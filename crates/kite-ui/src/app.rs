use eframe::egui;
use kite_net::NetError;

use crate::options_form::OptionsForm;
use crate::panels::request_panel::{self, Action};
use crate::panels::{options_panel, response_panel};
use crate::request_form::RequestForm;
use crate::response_view::{MAX_SHOWN_BYTES, ResponseView};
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
}

impl KiteApp {
    pub fn new() -> Self {
        Self {
            worker: Worker::new(),
            form: RequestForm::default(),
            options: OptionsForm::default(),
            job: None,
            state: ResponseState::Empty,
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
        let action = request_panel::show(ui, &mut self.form, self.job.is_some());
        options_panel::show(ui, &mut self.options);
        ui.separator();
        response_panel::show(ui, &mut self.state);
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
        egui::CentralPanel::default().show(ui, |ui| self.draw(ui));
    }
}
