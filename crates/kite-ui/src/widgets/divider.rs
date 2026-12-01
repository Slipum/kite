use eframe::egui::{CursorIcon, Rect, Sense, Stroke, Ui, pos2, vec2};

use crate::split::SPLITTER_WIDTH;
use crate::theme::Palette;

/// What the user did with a divider in this frame.
pub struct DividerEvent {
    /// How far the divider was dragged sideways, in points. Zero when not dragged.
    pub delta: f32,
    pub double_clicked: bool,
}

/// A vertical draggable divider. The line turns accent-colored on hover and drag.
pub fn show(ui: &mut Ui, p: &Palette, height: f32) -> DividerEvent {
    let size = vec2(SPLITTER_WIDTH, height);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let response = response.on_hover_cursor(CursorIcon::ResizeHorizontal);
    paint(ui, p, rect, response.dragged(), response.hovered());
    DividerEvent {
        delta: if response.dragged() {
            response.drag_delta().x
        } else {
            0.0
        },
        double_clicked: response.double_clicked(),
    }
}

fn paint(ui: &Ui, p: &Palette, rect: Rect, dragged: bool, hovered: bool) {
    let color = if dragged || hovered {
        p.accent
    } else {
        p.border
    };
    let width = if dragged { 2.5 } else { 1.5 };
    let x = rect.center().x;
    ui.painter().line_segment(
        [pos2(x, rect.top() + 6.0), pos2(x, rect.bottom() - 6.0)],
        Stroke::new(width, color),
    );
}
