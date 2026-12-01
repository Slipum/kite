//! Kite desktop app entry point.

mod app;
mod assets;
mod autosave;
mod dialog;
mod env_state;
mod headers_form;
mod icons;
mod options_form;
mod panels;
mod project_state;
mod request_form;
pub mod request_test;
mod response_view;
mod settings;
mod split;
mod tab_state;
mod tabs;
mod theme;
mod widgets;
mod worker;

use eframe::egui;

fn main() -> eframe::Result {
    let viewport = egui::ViewportBuilder::default()
        .with_title("Kite")
        .with_app_id("kite")
        .with_icon(assets::window_icon())
        .with_inner_size([1240.0, 780.0])
        .with_min_inner_size([860.0, 540.0]);
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "Kite",
        options,
        Box::new(|cc| {
            theme::apply(&cc.egui_ctx);
            Ok(Box::new(app::KiteApp::new(cc)))
        }),
    )
}
