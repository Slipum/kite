use eframe::egui::style::{WidgetVisuals, Widgets};
use eframe::egui::{
    Color32, Context, CornerRadius, FontFamily, FontId, Stroke, TextStyle, Visuals, vec2,
};

use super::fonts;
use super::palette::Palette;

const RADIUS: u8 = 10;

/// Colors, corner radius and selection for one theme.
pub fn visuals(p: &Palette, dark: bool) -> Visuals {
    let mut v = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    v.panel_fill = p.bg;
    v.window_fill = p.surface;
    v.window_stroke = Stroke::new(1.0, p.border);
    v.window_corner_radius = CornerRadius::same(14);
    v.menu_corner_radius = CornerRadius::same(RADIUS);
    v.extreme_bg_color = p.bg;
    v.faint_bg_color = p.surface_alt;
    v.code_bg_color = p.surface_alt;
    v.hyperlink_color = p.accent;
    v.error_fg_color = p.danger;
    v.warn_fg_color = p.warning;
    v.weak_text_color = Some(p.text_weak);
    v.selection.bg_fill = p.accent.gamma_multiply(0.3);
    v.selection.stroke = Stroke::new(1.0, p.accent);
    widgets(&mut v.widgets, p);
    v
}

fn widgets(w: &mut Widgets, p: &Palette) {
    let line = Stroke::new(1.0, p.border);
    let accent_line = Stroke::new(1.0, p.accent.gamma_multiply(0.7));
    style(&mut w.noninteractive, p.surface, line, p.text);
    style(&mut w.inactive, p.surface_alt, line, p.text);
    style(&mut w.hovered, p.border, accent_line, p.text);
    style(
        &mut w.active,
        p.accent.gamma_multiply(0.25),
        Stroke::new(1.0, p.accent),
        p.text,
    );
    style(&mut w.open, p.surface_alt, accent_line, p.text);
}

fn style(widget: &mut WidgetVisuals, fill: Color32, stroke: Stroke, text: Color32) {
    widget.bg_fill = fill;
    widget.weak_bg_fill = fill;
    widget.bg_stroke = stroke;
    widget.fg_stroke = Stroke::new(1.0, text);
    widget.corner_radius = CornerRadius::same(RADIUS);
}

/// Type scale and spacing, shared by both themes. Text is large and bold on purpose.
pub fn apply_style(ctx: &Context) {
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = vec2(12.0, 12.0);
        style.spacing.button_padding = vec2(16.0, 9.0);
        style.spacing.interact_size = vec2(40.0, 38.0);
        style.spacing.icon_width = 20.0;
        style.spacing.icon_width_inner = 12.0;
        style.text_styles = [
            (TextStyle::Heading, fonts::bold(21.0)),
            (TextStyle::Body, FontId::new(15.5, FontFamily::Proportional)),
            (
                TextStyle::Button,
                FontId::new(15.5, FontFamily::Proportional),
            ),
            (
                TextStyle::Small,
                FontId::new(13.5, FontFamily::Proportional),
            ),
            (
                TextStyle::Monospace,
                FontId::new(14.5, FontFamily::Monospace),
            ),
        ]
        .into();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_and_light_visuals_follow_the_palette() {
        let dark = visuals(&Palette::dark(), true);
        let light = visuals(&Palette::light(), false);
        assert!(dark.dark_mode && !light.dark_mode);
        assert_eq!(dark.panel_fill, Palette::dark().bg);
        assert_eq!(light.window_fill, Palette::light().surface);
    }

    #[test]
    fn every_widget_state_uses_the_same_corner_radius() {
        let v = visuals(&Palette::dark(), true);
        let radius = CornerRadius::same(RADIUS);
        assert_eq!(v.widgets.inactive.corner_radius, radius);
        assert_eq!(v.widgets.hovered.corner_radius, radius);
        assert_eq!(v.widgets.active.corner_radius, radius);
    }

    #[test]
    fn selection_uses_the_accent_color() {
        let v = visuals(&Palette::light(), false);
        assert_eq!(v.selection.stroke.color, Palette::light().accent);
    }
}
