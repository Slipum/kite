//! Dialogs and the actions they confirm.

use std::path::Path;

use eframe::egui::Context;

use super::KiteApp;
use crate::dialog::{Dialog, DialogKind};
use crate::panels::dialog_window::{self, Outcome};
use crate::panels::env_window;
use crate::request_form::RequestForm;
use crate::theme::Palette;

fn text<E: ToString>(error: &E) -> String {
    error.to_string()
}

impl KiteApp {
    /// Shows the open dialog and the environments window, and applies what the user chose.
    pub(super) fn draw_windows(&mut self, ctx: &Context) {
        let p = Palette::of_ctx(ctx);
        if let Some(dialog) = self.dialog.as_mut() {
            match dialog_window::show(ctx, &p, dialog) {
                Outcome::Confirm => self.confirm_dialog(),
                Outcome::Cancel => self.dialog = None,
                Outcome::None => {}
            }
        }
        if self.env.window_open {
            let event = env_window::show(ctx, &p, &mut self.env);
            self.handle_env_event(event);
        }
    }

    /// Applies the dialog. On failure the dialog stays open and shows the error.
    fn confirm_dialog(&mut self) {
        let Some(mut dialog) = self.dialog.take() else {
            return;
        };
        if let Err(message) = self.apply_dialog(&dialog) {
            dialog.error = Some(message);
            self.dialog = Some(dialog);
        }
    }

    fn apply_dialog(&mut self, dialog: &Dialog) -> Result<(), String> {
        let name = dialog.input.trim();
        match &dialog.kind {
            DialogKind::NewRequest { parent } => self.new_request(parent, name),
            DialogKind::NewFolder { parent } => self
                .project
                .create_folder(parent, name)
                .map(|_| ())
                .map_err(|err| text(&err)),
            DialogKind::Rename { path } => self.rename(path, name),
            DialogKind::Delete { path, .. } => self.delete(path),
            DialogKind::CreateProject { path } => self.create_project(path, name),
            DialogKind::SaveRequest { parent } => self.save_as(parent, name),
            DialogKind::CloseTab { index } => {
                self.tabs.close(*index);
                Ok(())
            }
            DialogKind::NewEnvironment => self.new_environment(name),
        }
    }

    fn new_request(&mut self, parent: &Path, name: &str) -> Result<(), String> {
        let mut form = RequestForm::default();
        name.clone_into(&mut form.name);
        let request = form.to_request();
        let path = self
            .project
            .create_request(parent, &request)
            .map_err(|err| text(&err))?;
        self.tabs.open_file(path, &request);
        Ok(())
    }

    fn rename(&mut self, path: &Path, name: &str) -> Result<(), String> {
        let is_folder = path.is_dir();
        let new_path = self.project.rename(path, name).map_err(|err| text(&err))?;
        if is_folder {
            self.tabs.path_renamed(path, &new_path);
        } else {
            self.tabs.request_renamed(path, &new_path, name);
        }
        Ok(())
    }

    fn delete(&mut self, path: &Path) -> Result<(), String> {
        self.project.delete(path).map_err(|err| text(&err))?;
        self.tabs.path_deleted(path);
        Ok(())
    }

    fn create_project(&mut self, path: &Path, name: &str) -> Result<(), String> {
        self.project.create(path, name).map_err(|err| text(&err))?;
        self.after_project_opened(path);
        Ok(())
    }

    /// Saves the current tab, which has no file yet, under `name` in `parent`.
    fn save_as(&mut self, parent: &Path, name: &str) -> Result<(), String> {
        let tab = self.tabs.current_mut();
        name.clone_into(&mut tab.form.name);
        let request = tab.form.to_request();
        let path = self
            .project
            .create_request(parent, &request)
            .map_err(|err| text(&err))?;
        self.tabs.current_mut().mark_saved(path);
        Ok(())
    }

    fn new_environment(&mut self, name: &str) -> Result<(), String> {
        let root = self
            .project
            .root()
            .map(Path::to_path_buf)
            .ok_or("Open a project first.")?;
        self.env.create(&root, name).map_err(|err| text(&err))
    }
}
