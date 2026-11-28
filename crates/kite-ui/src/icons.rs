//! The icons the app uses, under our own names.
//!
//! Glyphs come from the Phosphor icon font. Keeping the mapping in one file
//! means a renamed glyph breaks only this file.

use egui_phosphor::regular as ph;

pub const SEND: &str = ph::PAPER_PLANE_TILT;
pub const STOP: &str = ph::STOP;
pub const HEADERS: &str = ph::LIST_BULLETS;
pub const BODY: &str = ph::BRACKETS_CURLY;
pub const SETTINGS: &str = ph::SLIDERS_HORIZONTAL;
pub const TIME: &str = ph::CLOCK;
pub const SIZE: &str = ph::DATABASE;
pub const REDIRECT: &str = ph::ARROWS_CLOCKWISE;
pub const SECURITY: &str = ph::SHIELD_CHECK;
pub const PRETTY: &str = ph::SPARKLE;
pub const OK: &str = ph::CHECK_CIRCLE;
pub const ERROR: &str = ph::WARNING_CIRCLE;
pub const INFO: &str = ph::INFO;
#[allow(dead_code)]
pub const CANCELLED: &str = ph::X_CIRCLE;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_is_a_single_glyph() {
        let all = [
            SEND, STOP, HEADERS, BODY, SETTINGS, TIME, SIZE, REDIRECT, SECURITY, PRETTY, OK, ERROR,
            INFO, CANCELLED,
        ];
        for icon in all {
            assert_eq!(icon.chars().count(), 1, "{icon:?}");
        }
    }
}
