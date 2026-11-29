use eframe::egui::{self, CentralPanel, Frame, Margin, vec2};
use kite_net::NetError;

use crate::assets;
use crate::options_form::OptionsForm;
use crate::panels::request_panel::{self, LeftTab};
use crate::panels::response_panel;
use crate::panels::top_bar::{self, Action};
use crate::request_form::RequestForm;
use crate::response_view::{MAX_SHOWN_BYTES, ResponseView};
use crate::split::{self, SPLITTER_WIDTH};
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
        let widths = split::widths(usable_width, self.split_ratio);
        PaneSizes {
            height,
            left: vec2(widths.left, height),
            right: vec2(widths.right, height),
            usable_width,
        }
    }

    /// The draggable divider. Drag to resize the panes; double-click to reset to equal halves.
    fn draw_splitter(
        &mut self,
        ui: &mut egui::Ui,
        p: &Palette,
        height: f32,
        left_w: f32,
        usable_w: f32,
    ) {
        let size = vec2(SPLITTER_WIDTH, height);
        let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
        let resp = resp.on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
        if resp.dragged() {
            self.split_ratio = split::dragged_ratio(usable_w, left_w, resp.drag_delta().x);
        }
        if resp.double_clicked() {
            self.split_ratio = 0.5;
        }
        paint_splitter(ui, p, rect, resp.dragged(), resp.hovered());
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

/// Draws the vertical divider line, highlighted while hovered or dragged.
fn paint_splitter(ui: &egui::Ui, p: &Palette, rect: egui::Rect, dragged: bool, hovered: bool) {
    let color = if dragged || hovered {
        p.accent
    } else {
        p.border
    };
    let width = if dragged { 2.5 } else { 1.5 };
    let x = rect.center().x;
    ui.painter().line_segment(
        [
            egui::pos2(x, rect.top() + 6.0),
            egui::pos2(x, rect.bottom() - 6.0),
        ],
        egui::Stroke::new(width, color),
    );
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
