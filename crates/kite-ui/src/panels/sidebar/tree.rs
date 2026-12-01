use std::path::{Path, PathBuf};

use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{
    CollapsingHeader, CornerRadius, FontFamily, FontId, Response, RichText, Sense, Stroke, Ui,
};
use kite_core::model::{Method, Request};
use kite_core::storage::{FolderNode, Node, RequestNode};

use crate::icons;
use crate::theme::semantic::{method_color, short_label};
use crate::theme::{Palette, bold};

/// What the user did in the sidebar.
pub enum SidebarEvent {
    Open(PathBuf, Box<Request>),
    NewRequest(PathBuf),
    NewFolder(PathBuf),
    Rename(PathBuf, String),
    Delete(PathBuf, String),
    Move(PathBuf, PathBuf),
    OpenProject,
    Reload,
}

pub(super) fn show_nodes(
    ui: &mut Ui,
    p: &Palette,
    list: &[Node],
    active: Option<&Path>,
    events: &mut Vec<SidebarEvent>,
) {
    for node in list {
        match node {
            Node::Folder(folder) => folder_node(ui, p, folder, active, events),
            Node::Request(request) => request_node(ui, p, request, active, events),
        }
    }
}

fn folder_node(
    ui: &mut Ui,
    p: &Palette,
    folder: &FolderNode,
    active: Option<&Path>,
    events: &mut Vec<SidebarEvent>,
) {
    let title = RichText::new(format!("{}  {}", icons::FOLDER, folder.meta.name)).font(bold(15.5));
    let response = CollapsingHeader::new(title)
        .id_salt(&folder.dir)
        .default_open(true)
        .show(ui, |ui| show_nodes(ui, p, &folder.children, active, events));
    drop_target(ui, p, &response.header_response, &folder.dir, events);
    response
        .header_response
        .context_menu(|ui| folder_menu(ui, folder, events));
}

fn drop_target(
    ui: &Ui,
    p: &Palette,
    header: &Response,
    target_dir: &Path,
    events: &mut Vec<SidebarEvent>,
) {
    let hovered = header.dnd_hover_payload::<PathBuf>().is_some();
    if hovered {
        ui.painter().rect_stroke(
            header.rect.expand(1.0),
            CornerRadius::same(6),
            Stroke::new(1.5, p.accent),
            eframe::egui::StrokeKind::Inside,
        );
    }
    if let Some(source) = header.dnd_release_payload::<PathBuf>()
        && *source != target_dir
    {
        events.push(SidebarEvent::Move(
            (*source).clone(),
            target_dir.to_path_buf(),
        ));
    }
}

fn folder_menu(ui: &mut Ui, folder: &FolderNode, events: &mut Vec<SidebarEvent>) {
    if ui
        .button(format!("{}  New request", icons::NEW_REQUEST))
        .clicked()
    {
        events.push(SidebarEvent::NewRequest(folder.dir.clone()));
    }
    if ui
        .button(format!("{}  New folder", icons::NEW_FOLDER))
        .clicked()
    {
        events.push(SidebarEvent::NewFolder(folder.dir.clone()));
    }
    if ui.button(format!("{}  Rename", icons::RENAME)).clicked() {
        events.push(SidebarEvent::Rename(
            folder.dir.clone(),
            folder.meta.name.clone(),
        ));
    }
    if ui.button(format!("{}  Delete", icons::TRASH)).clicked() {
        events.push(SidebarEvent::Delete(
            folder.dir.clone(),
            folder.meta.name.clone(),
        ));
    }
}

fn request_node(
    ui: &mut Ui,
    p: &Palette,
    node: &RequestNode,
    active: Option<&Path>,
    events: &mut Vec<SidebarEvent>,
) {
    let selected = active == Some(node.path.as_path());
    let label = row_label(p, node.request.method, &node.request.name);
    let response: Response =
        ui.add(eframe::egui::Button::selectable(selected, label).sense(Sense::click_and_drag()));
    response.dnd_set_drag_payload(node.path.clone());
    paint_drag_hover(ui, p, &response);
    if response.clicked() {
        events.push(SidebarEvent::Open(
            node.path.clone(),
            Box::new(node.request.clone()),
        ));
    }
    response.context_menu(|ui| request_menu(ui, node, events));
}

fn paint_drag_hover(ui: &Ui, p: &Palette, response: &Response) {
    if response.dnd_hover_payload::<PathBuf>().is_some() {
        ui.painter().rect_stroke(
            response.rect.expand(1.0),
            CornerRadius::same(6),
            Stroke::new(1.5, p.accent),
            eframe::egui::StrokeKind::Inside,
        );
    }
}

fn request_menu(ui: &mut Ui, node: &RequestNode, events: &mut Vec<SidebarEvent>) {
    if ui.button(format!("{}  Rename", icons::RENAME)).clicked() {
        events.push(SidebarEvent::Rename(
            node.path.clone(),
            node.request.name.clone(),
        ));
    }
    if ui.button(format!("{}  Delete", icons::TRASH)).clicked() {
        events.push(SidebarEvent::Delete(
            node.path.clone(),
            node.request.name.clone(),
        ));
    }
}

/// The method in its color, then the request name.
fn row_label(p: &Palette, method: Method, name: &str) -> LayoutJob {
    let mut job = LayoutJob::default();
    let method_format = TextFormat {
        font_id: bold(12.5),
        color: method_color(method, p),
        ..TextFormat::default()
    };
    let name_format = TextFormat {
        font_id: FontId::new(15.0, FontFamily::Proportional),
        color: p.text,
        ..TextFormat::default()
    };
    job.append(short_label(method), 0.0, method_format);
    job.append(name, 8.0, name_format);
    job
}
