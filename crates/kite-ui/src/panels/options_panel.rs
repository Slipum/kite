use eframe::egui::{CollapsingHeader, DragValue, RichText, Ui};

use crate::icons;
use crate::options_form::OptionsForm;
use crate::theme::{Palette, semibold};

/// Collapsible network options.
pub fn show(ui: &mut Ui, p: &Palette, options: &mut OptionsForm) {
    let title = RichText::new(format!("{}  Network options", icons::SETTINGS))
        .font(semibold(13.0))
        .color(p.text_weak);
    CollapsingHeader::new(title).show(ui, |ui| {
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
        ui.horizontal(|ui| {
            ui.label("Proxy (empty: system settings)");
            ui.text_edit_singleline(&mut options.proxy);
        });
    });
}
