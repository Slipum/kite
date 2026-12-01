use eframe::egui::{ComboBox, Context, RichText, Ui, Window, vec2};

use crate::env_state::EnvState;
use crate::icons;
use crate::theme::Palette;
use crate::widgets::{buttons, kv_rows};

/// What the user asked for in the environments window.
pub enum EnvWindowEvent {
    None,
    Save(usize),
    Create,
    Delete(usize),
    Activate(String),
}

/// The environments window: pick one, edit its variables, save, create, delete, activate.
pub fn show(ctx: &Context, p: &Palette, env: &mut EnvState) -> EnvWindowEvent {
    let mut open = env.window_open;
    let mut event = EnvWindowEvent::None;
    Window::new("Environments")
        .open(&mut open)
        .collapsible(false)
        .default_width(560.0)
        .show(ctx, |ui| event = content(ui, p, env));
    env.window_open = open;
    event
}

fn content(ui: &mut Ui, p: &Palette, env: &mut EnvState) -> EnvWindowEvent {
    let mut event = picker_row(ui, p, env);
    if env.editors.is_empty() {
        ui.label(
            RichText::new("No environments yet. Create one with the plus button.")
                .color(p.text_weak),
        );
        return event;
    }
    ui.label(RichText::new("Use {{name}} in URLs, headers and bodies.").color(p.text_weak));
    let width = ui.available_width();
    let selected = env.selected;
    if let Some(editor) = env.selected_editor() {
        ui.allocate_ui(vec2(width, 260.0), |ui| {
            kv_rows::show(ui, p, &mut editor.form);
        });
        if editor.is_dirty() {
            ui.label(RichText::new("Unsaved changes").color(p.warning));
        }
        if buttons::primary(ui, p, icons::SAVE, "Save").clicked() {
            event = EnvWindowEvent::Save(selected);
        }
    }
    event
}

fn picker_row(ui: &mut Ui, p: &Palette, env: &mut EnvState) -> EnvWindowEvent {
    ui.horizontal(|ui| {
        let mut event = EnvWindowEvent::None;
        let names = env.names();
        let current = names.get(env.selected).cloned().unwrap_or_default();
        ComboBox::from_id_salt("env_edit")
            .selected_text(current)
            .show_ui(ui, |ui| {
                for (index, name) in names.iter().enumerate() {
                    ui.selectable_value(&mut env.selected, index, name);
                }
            });
        if buttons::icon(ui, p.accent, icons::ADD)
            .on_hover_text("New environment")
            .clicked()
        {
            event = EnvWindowEvent::Create;
        }
        if let Some(name) = names.get(env.selected) {
            event = row_actions(ui, p, env, name, event);
        }
        event
    })
    .inner
}

fn row_actions(
    ui: &mut Ui,
    p: &Palette,
    env: &EnvState,
    name: &str,
    current: EnvWindowEvent,
) -> EnvWindowEvent {
    let mut event = current;
    if buttons::icon(ui, p.text_weak, icons::TRASH)
        .on_hover_text("Delete environment")
        .clicked()
    {
        event = EnvWindowEvent::Delete(env.selected);
    }
    if env.active.as_deref() == Some(name) {
        ui.label(RichText::new("Active").color(p.success));
    } else if ui.button("Set active").clicked() {
        event = EnvWindowEvent::Activate(name.to_owned());
    }
    event
}
