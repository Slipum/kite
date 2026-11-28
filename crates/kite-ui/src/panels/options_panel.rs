use eframe::egui;

use crate::options_form::OptionsForm;

/// Collapsible network options.
pub fn show(ui: &mut egui::Ui, options: &mut OptionsForm) {
    egui::CollapsingHeader::new("Network options").show(ui, |ui| {
        ui.checkbox(&mut options.follow_redirects, "Follow redirects");
        ui.checkbox(&mut options.verify_tls, "Verify TLS certificates");
        ui.horizontal(|ui| {
            ui.label("Timeout, seconds");
            ui.add(egui::DragValue::new(&mut options.timeout_secs).range(1..=600));
        });
        ui.horizontal(|ui| {
            ui.label("Proxy (empty: system settings)");
            ui.text_edit_singleline(&mut options.proxy);
        });
    });
}
