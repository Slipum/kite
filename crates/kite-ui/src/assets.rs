//! Images that are compiled into the app.

use eframe::egui;

const ICON_256: &[u8] = include_bytes!("../../../assets/icons/icon-256.png");
const MARK_128: &[u8] = include_bytes!("../../../assets/icons/mark-128.rgba");
const MARK_SIZE: usize = 128;

/// The window and taskbar icon.
pub fn window_icon() -> egui::IconData {
    eframe::icon_data::from_png_bytes(ICON_256).expect("the bundled icon is a valid PNG")
}

/// The Kite mark (no background) for the header, as a GPU texture.
pub fn logo_texture(ctx: &egui::Context) -> egui::TextureHandle {
    let image = egui::ColorImage::from_rgba_unmultiplied([MARK_SIZE, MARK_SIZE], MARK_128);
    ctx.load_texture("kite-logo", image, egui::TextureOptions::LINEAR)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_icon_is_a_256_pixel_square() {
        let icon = window_icon();
        assert_eq!((icon.width, icon.height), (256, 256));
    }

    #[test]
    fn mark_has_one_rgba_pixel_per_position() {
        assert_eq!(MARK_128.len(), MARK_SIZE * MARK_SIZE * 4);
    }
}
