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

const SPLITTER_WIDTH: f32 = 10.0;
const MIN_PANE_WIDTH: f32 = 220.0;

struct PaneSizes {
    height: f32,
    left: egui::Vec2,
    right: egui::Vec2,
    usable_width: f32,
}

pub struct KiteApp {
    worker: Worker,
    form: RequestForm,
    options: OptionsForm,
    left_tab: LeftTab,
    job: Option<Job>,
    state: ResponseState,
    logo: egui::TextureHandle,
    split_ratio: f32,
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
            split_ratio: 0.5,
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

    fn pane_sizes(&self, ui: &egui::Ui) -> PaneSizes {
        let available = ui.available_size();
        let spacing = ui.spacing().item_spacing.x;
        let height = available.y.max(0.0);
        let usable_width = (available.x - SPLITTER_WIDTH - spacing * 2.0).max(0.0);
        let max_left = (usable_width - MIN_PANE_WIDTH).max(0.0);
        let min_left = MIN_PANE_WIDTH.min(usable_width);
        let left_w = (usable_width * self.split_ratio)
            .clamp(min_left, max_left)
            .floor();
        let right_w = (usable_width - left_w).max(0.0).floor();

        PaneSizes {
            height,
            left: vec2(left_w, height),
            right: vec2(right_w, height),
            usable_width,
        }
    }

    fn draw_splitter(
        &mut self,
        ui: &mut egui::Ui,
        p: &Palette,
        height: f32,
        left_w: f32,
        usable_w: f32,
    ) {
        let (rect, resp) = ui.allocate_exact_size(vec2(SPLITTER_WIDTH, height), egui::Sense::drag());
        let resp = resp.on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
        if resp.dragged() && usable_w > 0.0 {
            let max_left = (usable_w - MIN_PANE_WIDTH).max(0.0);
            let min_left = MIN_PANE_WIDTH.min(usable_w);
            let next_left = (left_w + resp.drag_delta().x).clamp(min_left, max_left);
            self.split_ratio = next_left / usable_w;
        }
        let color = if resp.dragged() || resp.hovered() {
            p.accent
        } else {
            p.border
        };
        let width = if resp.dragged() { 2.5 } else { 1.5 };
        let x = rect.center().x;
        ui.painter().line_segment(
            [egui::pos2(x, rect.top() + 6.0), egui::pos2(x, rect.bottom() - 6.0)],
            egui::Stroke::new(width, color),
        );
    }

    fn draw_panes(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let sizes = self.pane_sizes(ui);
        ui.horizontal_top(|ui| {
            pane::show(ui, p, sizes.left, |ui| {
                request_panel::show(ui, p, &mut self.form, &mut self.options, &mut self.left_tab);
            });
            self.draw_splitter(ui, p, sizes.height, sizes.left.x, sizes.usable_width);
            pane::show(ui, p, sizes.right, |ui| {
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