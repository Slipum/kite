use std::path::{Path, PathBuf};

use kite_core::model::Request;

use crate::tab_state::TabState;

/// The open request tabs. There is always at least one.
pub struct Tabs {
    pub items: Vec<TabState>,
    pub active: usize,
}

impl Default for Tabs {
    fn default() -> Self {
        Self {
            items: vec![TabState::untitled()],
            active: 0,
        }
    }
}

impl Tabs {
    pub fn current(&self) -> &TabState {
        &self.items[self.active.min(self.items.len() - 1)]
    }

    pub fn current_mut(&mut self) -> &mut TabState {
        let index = self.active.min(self.items.len() - 1);
        &mut self.items[index]
    }

    pub fn select(&mut self, index: usize) {
        if index < self.items.len() {
            self.active = index;
        }
    }

    pub fn new_tab(&mut self) {
        self.items.push(TabState::untitled());
        self.active = self.items.len() - 1;
    }

    /// Opens a request file in a tab, or switches to the tab that already has it.
    pub fn open_file(&mut self, path: PathBuf, request: &Request) {
        let existing = self
            .items
            .iter()
            .position(|tab| tab.path.as_deref() == Some(path.as_path()));
        if let Some(index) = existing {
            self.active = index;
            return;
        }
        self.items.push(TabState::from_file(path, request));
        self.active = self.items.len() - 1;
    }

    /// Closes a tab. Closing the last one leaves a fresh empty tab.
    pub fn close(&mut self, index: usize) {
        if index >= self.items.len() {
            return;
        }
        self.items.remove(index);
        if self.items.is_empty() {
            self.items.push(TabState::untitled());
            self.active = 0;
            return;
        }
        if index < self.active {
            self.active -= 1;
        }
        self.active = self.active.min(self.items.len() - 1);
    }

    /// A file or folder was renamed or moved: tabs inside it follow.
    pub fn path_renamed(&mut self, old: &Path, new: &Path) {
        for tab in &mut self.items {
            let Some(path) = &tab.path else { continue };
            if let Ok(rest) = path.strip_prefix(old) {
                let moved = if rest.as_os_str().is_empty() {
                    new.to_path_buf()
                } else {
                    new.join(rest)
                };
                tab.path = Some(moved);
            }
        }
    }

    /// A request file was renamed: its tab follows and takes the new request name.
    pub fn request_renamed(&mut self, old: &Path, new: &Path, name: &str) {
        self.path_renamed(old, new);
        for tab in &mut self.items {
            if tab.path.as_deref() == Some(new) {
                tab.rename_to(name);
            }
        }
    }

    /// A file or folder was deleted: tabs inside it keep their content but lose their file.
    pub fn path_deleted(&mut self, path: &Path) {
        for tab in &mut self.items {
            if tab.path.as_deref().is_some_and(|p| p.starts_with(path)) {
                tab.detach();
            }
        }
    }
}

#[cfg(test)]
mod tests;
