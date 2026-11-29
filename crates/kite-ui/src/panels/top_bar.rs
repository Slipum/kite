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

/// The request bar across the whole window: logo, method, URL, Send/Cancel.
pub fn show(
    ui: &mut Ui,
    p: &Palette,
    logo: &TextureHandle,
    form: &mut RequestForm,
    sending: bool,
) -> Action {
    ui.horizontal(|ui| {
        let image = Image::from_texture(SizedTexture::from_handle(logo));
        ui.add(image.fit_to_exact_size(vec2(38.0, 38.0)));
        method_combo(ui, p, &mut form.method);
        let width = (ui.available_width() - 140.0).max(160.0);
        let url = inputs::single(ui, &mut form.url, "https://api.example.com/path", width);
        let enter = url.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
        action_button(ui, p, sending, enter)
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
