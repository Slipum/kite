use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{
    Button, Color32, CornerRadius, FontFamily, FontId, Frame, Margin, ScrollArea, Stroke, Ui,
};

use crate::icons;
use crate::tab_state::TabState;
use crate::tabs::Tabs;
use crate::theme::semantic::{method_color, short_label};
use crate::theme::{Palette, bold};
use crate::widgets::buttons;

/// What the user did with the tab strip.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabEvent {
    Select(usize),
    Close(usize),
    New,
}

const MAX_TITLE_CHARS: usize = 22;

/// The strip of open request tabs, with a plus button at the end.
pub fn show(ui: &mut Ui, p: &Palette, tabs: &Tabs) -> Option<TabEvent> {
    let mut event = None;
    ScrollArea::horizontal()
        .id_salt("request_tabs")
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for (index, tab) in tabs.items.iter().enumerate() {
                    if let Some(found) = pill(ui, p, index, tab, index == tabs.active) {
                        event = Some(found);
                    }
                }
                if buttons::icon(ui, p.accent, icons::ADD)
                    .on_hover_text("New request")
                    .clicked()
                {
                    event = Some(TabEvent::New);
                }
            });
        });
    event
}

fn pill(
    ui: &mut Ui,
    p: &Palette,
    index: usize,
    tab: &TabState,
    selected: bool,
) -> Option<TabEvent> {
    let mut event = None;
    let (fill, stroke) = if selected {
        (p.surface_alt, Stroke::new(1.0, p.border))
    } else {
        (Color32::TRANSPARENT, Stroke::NONE)
    };
    ui.push_id(index, |ui| {
        Frame::new()
            .fill(fill)
            .stroke(stroke)
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(8, 2))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                if ui.add(Button::new(label(p, tab)).frame(false)).clicked() {
                    event = Some(TabEvent::Select(index));
                }
                if buttons::compact_icon(ui, p.text_weak, icons::CLOSE)
                    .on_hover_text("Close")
                    .clicked()
                {
                    event = Some(TabEvent::Close(index));
                }
            });
    });
    event
}

/// Method, title, and a dot when there are unsaved changes.
fn label(p: &Palette, tab: &TabState) -> LayoutJob {
    let mut job = LayoutJob::default();
    let method = TextFormat {
        font_id: bold(12.5),
        color: method_color(tab.form.method, p),
        ..TextFormat::default()
    };
    let title = TextFormat {
        font_id: FontId::new(15.0, FontFamily::Proportional),
        color: p.text,
        ..TextFormat::default()
    };
    job.append(short_label(tab.form.method), 0.0, method);
    job.append(&shorten(tab.title(), MAX_TITLE_CHARS), 8.0, title);
    if tab.is_dirty() {
        let dot = TextFormat {
            font_id: bold(16.0),
            color: p.accent,
            ..TextFormat::default()
        };
        job.append("\u{2022}", 6.0, dot);
    }
    job
}

/// Cuts a long title to `max` characters, ending with an ellipsis.
fn shorten(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }
    let kept: String = text.chars().take(max.saturating_sub(1)).collect();
    format!("{kept}\u{2026}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_titles_are_kept() {
        assert_eq!(shorten("Get user", 22), "Get user");
        assert_eq!(shorten("12345", 5), "12345");
    }

    #[test]
    fn long_titles_end_with_an_ellipsis_and_fit() {
        let cut = shorten("A very long request title indeed", 10);
        assert_eq!(cut.chars().count(), 10);
        assert!(cut.ends_with('\u{2026}'));
    }

    #[test]
    fn counts_characters_not_bytes() {
        assert_eq!(shorten("Привет, мир! Это тест", 8).chars().count(), 8);
    }

    #[test]
    fn a_limit_of_zero_does_not_panic() {
        assert_eq!(shorten("abc", 0), "\u{2026}");
    }
}
