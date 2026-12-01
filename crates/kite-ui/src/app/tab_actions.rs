//! Tab handling: events, closing, saving, autosave.

use std::path::Path;
use std::time::Instant;

use eframe::egui::Context;

use super::KiteApp;
use crate::autosave;
use crate::dialog::{Dialog, DialogKind};
use crate::panels::tabs_bar::TabEvent;
use crate::tab_state::TabState;

impl KiteApp {
    /// Takes the results of requests that finished.
    pub(super) fn poll_tabs(&mut self) {
        for tab in &mut self.tabs.items {
            tab.poll();
        }
    }

    pub(super) fn handle_tab_event(&mut self, event: TabEvent) {
        match event {
            TabEvent::Select(index) => self.tabs.select(index),
            TabEvent::New => self.tabs.new_tab(),
            TabEvent::Close(index) => self.request_close(index),
        }
    }

    /// Closes a tab, asking first when it has unsaved changes.
    pub(super) fn request_close(&mut self, index: usize) {
        let dirty = self.tabs.items.get(index).is_some_and(TabState::is_dirty);
        if dirty {
            self.dialog = Some(Dialog::new(DialogKind::CloseTab { index }, ""));
        } else {
            self.tabs.close(index);
        }
    }

    pub(super) fn save_current(&mut self) {
        self.save_tab(self.tabs.active);
    }

    /// Writes a tab to its file. A tab without a file asks for a name first.
    fn save_tab(&mut self, index: usize) {
        let Some(tab) = self.tabs.items.get(index) else {
            return;
        };
        let request = tab.form.to_request();
        let Some(path) = tab.path.clone() else {
            self.ask_save_as(index);
            return;
        };
        match self.project.save_request(&path, &request) {
            Ok(()) => self.tabs.items[index].mark_saved(path),
            Err(error) => self.project.complain(&format!("Cannot save: {error}")),
        }
    }

    fn ask_save_as(&mut self, index: usize) {
        let Some(root) = self.project.root().map(Path::to_path_buf) else {
            self.project.complain("Open a project to save requests.");
            return;
        };
        self.tabs.select(index);
        let name = self.tabs.current().title().to_owned();
        self.dialog = Some(Dialog::new(DialogKind::SaveRequest { parent: root }, name));
    }

    /// When autosave is on, saves tabs that have had unsaved changes for a second.
    /// Tabs without a file are never autosaved: they need a name.
    pub(super) fn autosave(&mut self, ctx: &Context) {
        if !self.settings.autosave {
            return;
        }
        let now = Instant::now();
        let mut due = Vec::new();
        for (index, tab) in self.tabs.items.iter_mut().enumerate() {
            if tab.path.is_none() {
                continue;
            }
            let dirty = tab.is_dirty();
            if autosave::is_due(dirty, &mut tab.dirty_since, now) {
                due.push(index);
            } else if dirty {
                ctx.request_repaint_after(autosave::DELAY);
            }
        }
        for index in due {
            self.save_tab(index);
        }
    }
}
