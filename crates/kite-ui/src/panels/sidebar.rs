use std::path::Path;

use eframe::egui::{Align, Layout, RichText, ScrollArea, Ui};

use crate::icons;
use crate::project_state::ProjectState;
use crate::theme::{Palette, bold};
use crate::widgets::buttons;

mod tree;

pub use tree::SidebarEvent;

/// The project sidebar: project name, actions, the tree of folders and requests.
pub fn show(
    ui: &mut Ui,
    p: &Palette,
    project: &ProjectState,
    active: Option<&Path>,
) -> Vec<SidebarEvent> {
    let mut events = Vec::new();
    let Some(opened) = &project.opened else {
        empty_state(ui, p, &mut events);
        return events;
    };
    ui.label(RichText::new(&opened.project.name).font(bold(18.0)));
    toolbar(ui, p, &opened.root, &mut events);
    status_line(ui, p, project);
    ScrollArea::vertical()
        .id_salt("project_tree")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.with_layout(Layout::top_down_justified(Align::Min), |ui| {
                tree::show_nodes(ui, p, &opened.tree.nodes, active, &mut events);
            });
        });
    events
}

fn empty_state(ui: &mut Ui, p: &Palette, events: &mut Vec<SidebarEvent>) {
    ui.vertical_centered(|ui| {
        ui.add_space(28.0);
        ui.label(RichText::new(icons::FOLDER_OPEN).size(40.0).color(p.accent));
        ui.label(RichText::new("No project open").font(bold(17.0)));
        ui.label(RichText::new("A project is a folder of request files.").color(p.text_weak));
        ui.add_space(8.0);
        if buttons::primary(ui, p, icons::FOLDER_OPEN, "Open").clicked() {
            events.push(SidebarEvent::OpenProject);
        }
    });
}

fn toolbar(ui: &mut Ui, p: &Palette, root: &Path, events: &mut Vec<SidebarEvent>) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        if buttons::icon(ui, p.text_weak, icons::FOLDER_OPEN)
            .on_hover_text("Open another project")
            .clicked()
        {
            events.push(SidebarEvent::OpenProject);
        }
        if buttons::icon(ui, p.accent, icons::NEW_REQUEST)
            .on_hover_text("New request")
            .clicked()
        {
            events.push(SidebarEvent::NewRequest(root.to_path_buf()));
        }
        if buttons::icon(ui, p.text_weak, icons::NEW_FOLDER)
            .on_hover_text("New folder")
            .clicked()
        {
            events.push(SidebarEvent::NewFolder(root.to_path_buf()));
        }
        if buttons::icon(ui, p.text_weak, icons::RELOAD)
            .on_hover_text("Reload from disk")
            .clicked()
        {
            events.push(SidebarEvent::Reload);
        }
    });
}

fn status_line(ui: &mut Ui, p: &Palette, project: &ProjectState) {
    if let Some(status) = &project.status {
        let color = if status.is_error {
            p.danger
        } else {
            p.text_weak
        };
        ui.label(RichText::new(&status.text).small().color(color));
    }
}
