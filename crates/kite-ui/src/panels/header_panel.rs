use eframe::egui::load::SizedTexture;
use eframe::egui::{Image, RichText, TextureHandle, Ui, vec2};

use crate::theme::{Palette, semibold};
use crate::widgets::chip;

/// The top bar: logo, name, version.
pub fn show(ui: &mut Ui, p: &Palette, logo: &TextureHandle) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.add(
            Image::from_texture(SizedTexture::from_handle(logo))
                .fit_to_exact_size(vec2(30.0, 30.0)),
        );
        ui.label(RichText::new("Kite").font(semibold(22.0)));
        chip::show(ui, concat!("v", env!("CARGO_PKG_VERSION")), p.text_weak);
    });
}
