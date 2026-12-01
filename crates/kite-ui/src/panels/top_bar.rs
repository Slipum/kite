use eframe::egui::load::SizedTexture;
use eframe::egui::{ComboBox, Image, Key, RichText, TextureHandle, Ui, vec2};
use kite_core::model::Method;

use crate::icons;
use crate::request_form::RequestForm;
use crate::theme::semantic::method_color;
use crate::theme::{Palette, bold};
use crate::widgets::{buttons, inputs};

/// What the user asked for in this frame.
pub enum Action {
    None,
    Send,
    Cancel,
}

/// A change in the environment picker.
pub enum EnvEvent {
    Select(Option<String>),
    Manage,
}

/// What the environment picker shows.
pub struct EnvPicker<'a> {
    pub names: &'a [String],
    pub active: Option<&'a str>,
    /// False when no project is open: environments belong to a project.
    pub enabled: bool,
}

pub struct BarOutput {
    pub action: Action,
    pub env: Option<EnvEvent>,
}

const SEND_WIDTH: f32 = 140.0;
const ENV_WIDTH: f32 = 190.0;

/// The request bar across the whole window: logo, method, URL, environment, Send/Cancel.
pub fn show(
    ui: &mut Ui,
    p: &Palette,
    logo: &TextureHandle,
    form: &mut RequestForm,
    sending: bool,
    picker: &EnvPicker,
) -> BarOutput {
    ui.horizontal(|ui| {
        let image = Image::from_texture(SizedTexture::from_handle(logo));
        ui.add(image.fit_to_exact_size(vec2(38.0, 38.0)));
        method_combo(ui, p, &mut form.method);
        let width = (ui.available_width() - SEND_WIDTH - ENV_WIDTH).max(140.0);
        let url = inputs::single(ui, &mut form.url, "https://api.example.com/path", width);
        let enter = url.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
        let env = env_combo(ui, p, picker);
        BarOutput {
            action: action_button(ui, p, sending, enter),
            env,
        }
    })
    .inner
}

fn action_button(ui: &mut Ui, p: &Palette, sending: bool, enter_pressed: bool) -> Action {
    if sending {
        if buttons::secondary(ui, p, icons::STOP, "Cancel").clicked() {
            return Action::Cancel;
        }
    } else if buttons::primary(ui, p, icons::SEND, "Send").clicked() || enter_pressed {
        return Action::Send;
    }
    Action::None
}

fn method_combo(ui: &mut Ui, p: &Palette, method: &mut Method) {
    let selected = RichText::new(method.as_str())
        .color(method_color(*method, p))
        .font(bold(16.0));
    ComboBox::from_id_salt("method")
        .selected_text(selected)
        .width(116.0)
        .show_ui(ui, |ui| {
            for candidate in Method::ALL {
                let label = RichText::new(candidate.as_str())
                    .color(method_color(candidate, p))
                    .font(bold(15.5));
                ui.selectable_value(method, candidate, label);
            }
        });
}

fn env_combo(ui: &mut Ui, p: &Palette, picker: &EnvPicker) -> Option<EnvEvent> {
    let mut event = None;
    let shown = picker.active.unwrap_or("No environment");
    let text = RichText::new(format!("{}  {shown}", icons::ENVIRONMENT)).color(p.text_weak);
    ui.add_enabled_ui(picker.enabled, |ui| {
        ComboBox::from_id_salt("environment")
            .selected_text(text)
            .width(ENV_WIDTH - 24.0)
            .show_ui(ui, |ui| event = env_items(ui, picker));
    });
    event
}

fn env_items(ui: &mut Ui, picker: &EnvPicker) -> Option<EnvEvent> {
    let mut event = None;
    if ui
        .selectable_label(picker.active.is_none(), "No environment")
        .clicked()
    {
        event = Some(EnvEvent::Select(None));
    }
    for name in picker.names {
        if ui
            .selectable_label(picker.active == Some(name.as_str()), name)
            .clicked()
        {
            event = Some(EnvEvent::Select(Some(name.clone())));
        }
    }
    ui.separator();
    if ui
        .button(format!("{}  Manage environments", icons::MANAGE))
        .clicked()
    {
        event = Some(EnvEvent::Manage);
    }
    event
}
