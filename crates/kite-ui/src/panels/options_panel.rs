use eframe::egui::{DragValue, RichText, Ui};

use crate::icons;
use crate::options_form::OptionsForm;
use crate::theme::{Palette, bold};
use crate::widgets::inputs;

/// Options for every request: autosave and the network settings.
pub fn show(ui: &mut Ui, p: &Palette, options: &mut OptionsForm, autosave: &mut bool) {
    ui.checkbox(autosave, format!("{}  Autosave requests", icons::SAVE));
    ui.checkbox(
        &mut options.follow_redirects,
        format!("{}  Follow redirects", icons::REDIRECT),
    );
    ui.checkbox(
        &mut options.verify_tls,
        format!("{}  Verify TLS certificates", icons::SECURITY),
    );
    ui.horizontal(|ui| {
        ui.label(format!("{}  Timeout, seconds", icons::TIME));
        ui.add(DragValue::new(&mut options.timeout_secs).range(1..=600));
    });
    ui.label(RichText::new("Proxy").font(bold(15.0)).color(p.text_weak));
    let width = ui.available_width();
    inputs::single(ui, &mut options.proxy, "empty: use system settings", width);
}
