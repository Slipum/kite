//! Project handling: opening, sidebar events, environments.

use std::path::Path;

use kite_core::storage::StorageError;

use super::KiteApp;
use crate::dialog::{Dialog, DialogKind};
use crate::env_state::EnvState;
use crate::panels::env_window::EnvWindowEvent;
use crate::panels::sidebar::SidebarEvent;

impl KiteApp {
    /// Opens the project of the last run, if it is still there.
    pub(super) fn reopen_last_project(&mut self) {
        let Some(path) = self.settings.last_project.clone() else {
            return;
        };
        if self.project.open(&path).is_ok() {
            self.after_project_opened(&path);
        } else {
            self.settings.last_project = None;
        }
    }

    pub(super) fn handle_sidebar(&mut self, event: SidebarEvent) {
        let dialog = match event {
            SidebarEvent::Open(path, request) => {
                self.tabs.open_file(path, &request);
                return;
            }
            SidebarEvent::OpenProject => return self.pick_project(),
            SidebarEvent::Reload => return self.reload_project(),
            SidebarEvent::NewRequest(parent) => Dialog::new(DialogKind::NewRequest { parent }, ""),
            SidebarEvent::NewFolder(parent) => Dialog::new(DialogKind::NewFolder { parent }, ""),
            SidebarEvent::Rename(path, name) => Dialog::new(DialogKind::Rename { path }, name),
            SidebarEvent::Delete(path, name) => Dialog::new(DialogKind::Delete { path, name }, ""),
            SidebarEvent::Move(from, to_dir) => {
                self.move_node(&from, &to_dir);
                return;
            }
        };
        self.dialog = Some(dialog);
    }

    fn reload_project(&mut self) {
        match self.project.reload() {
            Ok(()) => self.project.say("Reloaded from disk."),
            Err(error) => self.project.complain(&error.to_string()),
        }
    }

    /// Asks for a folder with the system dialog and opens it.
    fn pick_project(&mut self) {
        let picked = rfd::FileDialog::new()
            .set_title("Open a Kite project folder")
            .pick_folder();
        if let Some(path) = picked {
            self.open_project(&path);
        }
    }

    /// Opens a project. A folder that is not a project yet gets a question.
    fn open_project(&mut self, path: &Path) {
        match self.project.open(path) {
            Ok(()) => self.after_project_opened(path),
            Err(StorageError::NotAProject(_)) => {
                let name = path
                    .file_name()
                    .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                let kind = DialogKind::CreateProject {
                    path: path.to_path_buf(),
                };
                self.dialog = Some(Dialog::new(kind, name));
            }
            Err(error) => self.project.complain(&error.to_string()),
        }
    }

    /// Remembers the project and loads its environments.
    pub(super) fn after_project_opened(&mut self, path: &Path) {
        self.settings.last_project = Some(path.to_path_buf());
        let active = self
            .project
            .opened
            .as_ref()
            .and_then(|o| o.project.active_environment.clone());
        match EnvState::load(path, active.as_deref()) {
            Ok(env) => self.env = env,
            Err(error) => {
                self.env = EnvState::default();
                self.project.complain(&format!("Environments: {error}"));
            }
        }
    }

    pub(super) fn select_env(&mut self, name: Option<String>) {
        let Some(root) = self.project.root().map(Path::to_path_buf) else {
            return;
        };
        if let Err(error) = self.env.set_active(&root, name) {
            self.project
                .complain(&format!("Cannot switch environment: {error}"));
        }
    }

    pub(super) fn handle_env_event(&mut self, event: EnvWindowEvent) {
        let Some(root) = self.project.root().map(Path::to_path_buf) else {
            return;
        };
        let result = match event {
            EnvWindowEvent::None => Ok(()),
            EnvWindowEvent::Save(index) => self.env.save(&root, index),
            EnvWindowEvent::Delete(index) => self.env.delete(&root, index),
            EnvWindowEvent::Activate(name) => self.env.set_active(&root, Some(name)),
            EnvWindowEvent::Create => {
                self.dialog = Some(Dialog::new(DialogKind::NewEnvironment, ""));
                Ok(())
            }
        };
        if let Err(error) = result {
            self.project.complain(&error.to_string());
        }
    }

    fn move_node(&mut self, from: &Path, to_dir: &Path) {
        if from.parent() == Some(to_dir) || from == to_dir {
            return;
        }
        match self.project.move_node(from, to_dir) {
            Ok(moved) => {
                self.tabs.path_renamed(from, &moved);
                self.project.say("Moved.");
            }
            Err(error) => self.project.complain(&error.to_string()),
        }
    }
}
