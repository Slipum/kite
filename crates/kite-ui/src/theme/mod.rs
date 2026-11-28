//! The look of the app: fonts, colors, spacing. See `docs/DESIGN.md`.

#[cfg(test)]
mod contrast;
mod fonts;
pub mod palette;
pub mod semantic;
mod visuals;

use eframe::egui::{Context, Theme};

pub use fonts::semibold;
pub use palette::Palette;

/// Installs fonts and both themes. egui picks dark or light from the system.
pub fn apply(ctx: &Context) {
    fonts::install(ctx);
    ctx.set_visuals_of(Theme::Dark, visuals::visuals(&Palette::dark(), true));
    ctx.set_visuals_of(Theme::Light, visuals::visuals(&Palette::light(), false));
    visuals::apply_style(ctx);
}
