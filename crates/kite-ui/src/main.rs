//! Kite desktop app entry point.

mod app;
mod options_form;
mod panels;
mod request_form;
mod response_view;
mod worker;

use eframe::egui;

fn main() -> eframe::Result {
    let viewport = egui::ViewportBuilder::default()
        .with_inner_size([1000.0, 720.0])
        .with_min_inner_size([600.0, 400.0]);
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "Kite",
        options,
        Box::new(|_cc| Ok(Box::new(app::KiteApp::new()))),
    )
}
