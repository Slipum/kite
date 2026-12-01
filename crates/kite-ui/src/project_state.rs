use std::path::{Path, PathBuf};

use kite_core::model::Request;
use kite_core::storage::{self, OpenedProject, StorageError, folder_ops, node_ops, request_ops};

/// A short message for the user, shown under the sidebar.
pub struct Status {
    pub text: String,
    pub is_error: bool,
}

/// The open project folder and the actions on it. Every change on disk is
/// followed by a reload, so the tree always shows what is really there.
#[derive(Default)]
pub struct ProjectState {
    pub opened: Option<OpenedProject>,
    pub status: Option<Status>,
}

impl ProjectState {
    pub fn root(&self) -> Option<&Path> {
        self.opened.as_ref().map(|opened| opened.root.as_path())
    }

    pub fn open(&mut self, root: &Path) -> Result<(), StorageError> {
        self.opened = Some(storage::open_project(root)?);
        Ok(())
    }

    /// Turns a plain folder into a project and opens it.
    pub fn create(&mut self, root: &Path, name: &str) -> Result<(), StorageError> {
        self.opened = Some(storage::create_project(root, name)?);
        Ok(())
    }

    pub fn reload(&mut self) -> Result<(), StorageError> {
        let Some(root) = self.root().map(Path::to_path_buf) else {
            return Ok(());
        };
        self.open(&root)
    }

    pub fn create_folder(&mut self, parent: &Path, name: &str) -> Result<PathBuf, StorageError> {
        let dir = folder_ops::create_folder(parent, name)?;
        self.reload()?;
        Ok(dir)
    }

    pub fn create_request(
        &mut self,
        parent: &Path,
        request: &Request,
    ) -> Result<PathBuf, StorageError> {
        let path = request_ops::create_request(parent, request)?;
        self.reload()?;
        Ok(path)
    }

    /// Renames a folder or a request file. Returns the new path.
    pub fn rename(&mut self, path: &Path, name: &str) -> Result<PathBuf, StorageError> {
        let renamed = if path.is_dir() {
            folder_ops::rename_folder(path, name)?
        } else {
            request_ops::rename_request(path, name)?
        };
        self.reload()?;
        Ok(renamed)
    }

    pub fn delete(&mut self, path: &Path) -> Result<(), StorageError> {
        node_ops::delete_node(path)?;
        self.reload()
    }

    pub fn save_request(&mut self, path: &Path, request: &Request) -> Result<(), StorageError> {
        request_ops::save_request(path, request)?;
        self.reload()
    }

    pub fn say(&mut self, text: &str) {
        self.status = Some(Status {
            text: text.to_owned(),
            is_error: false,
        });
    }

    pub fn complain(&mut self, text: &str) {
        self.status = Some(Status {
            text: text.to_owned(),
            is_error: true,
        });
    }

    /// Moves a folder or request file into `to_dir`. Returns the new path.
    pub fn move_node(&mut self, from: &Path, to_dir: &Path) -> Result<PathBuf, StorageError> {
        let moved = node_ops::move_node(from, to_dir)?;
        self.reload()?;
        Ok(moved)
    }
}

#[cfg(test)]
mod tests;
