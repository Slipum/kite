use std::collections::BTreeMap;
use std::path::Path;

use kite_core::model::Environment;
use kite_core::storage::{StorageError, environments};
use kite_core::variables::Variables;

use crate::headers_form::HeadersForm;

/// One environment in the editor: its variables as key/value rows.
pub struct EnvEditor {
    pub name: String,
    pub form: HeadersForm,
    saved: Vec<(String, String)>,
}

impl EnvEditor {
    fn new(name: String, environment: &Environment) -> Self {
        let pairs: Vec<(String, String)> = environment
            .variables
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        Self {
            name,
            form: HeadersForm::from_pairs(pairs.clone()),
            saved: pairs,
        }
    }

    pub fn is_dirty(&self) -> bool {
        self.form.to_pairs() != self.saved
    }

    fn variables(&self) -> Variables {
        self.form.to_pairs().into_iter().collect::<BTreeMap<_, _>>()
    }
}

/// The environments of the open project, and which one is active.
#[derive(Default)]
pub struct EnvState {
    pub editors: Vec<EnvEditor>,
    pub active: Option<String>,
    pub window_open: bool,
    /// Index of the environment shown in the editor window.
    pub selected: usize,
}

impl EnvState {
    /// Reads the environments of a project. An unknown `active` name is dropped.
    pub fn load(root: &Path, active: Option<&str>) -> Result<Self, StorageError> {
        let list = environments::list(root)?;
        let editors: Vec<EnvEditor> = list
            .items
            .iter()
            .map(|item| EnvEditor::new(item.name.clone(), &item.environment))
            .collect();
        let active = active
            .filter(|name| editors.iter().any(|e| e.name == *name))
            .map(str::to_owned);
        Ok(Self {
            editors,
            active,
            window_open: false,
            selected: 0,
        })
    }

    pub fn names(&self) -> Vec<String> {
        self.editors
            .iter()
            .map(|editor| editor.name.clone())
            .collect()
    }

    /// Variables of the active environment as currently edited. Without one: none.
    pub fn variables(&self) -> Variables {
        let active = self
            .editors
            .iter()
            .find(|e| Some(&e.name) == self.active.as_ref());
        active.map(EnvEditor::variables).unwrap_or_default()
    }

    pub fn set_active(&mut self, root: &Path, name: Option<String>) -> Result<(), StorageError> {
        environments::set_active(root, name.as_deref())?;
        self.active = name;
        Ok(())
    }

    /// Creates an empty environment and selects it in the editor.
    pub fn create(&mut self, root: &Path, name: &str) -> Result<(), StorageError> {
        let stored = environments::save(root, name, &Environment::default())?;
        if self.editors.iter().any(|editor| editor.name == stored) {
            return Err(StorageError::AlreadyExists(
                root.join("environments").join(stored),
            ));
        }
        self.editors
            .push(EnvEditor::new(stored.clone(), &Environment::default()));
        self.editors.sort_by(|a, b| a.name.cmp(&b.name));
        self.selected = self
            .editors
            .iter()
            .position(|e| e.name == stored)
            .unwrap_or(0);
        Ok(())
    }

    pub fn save(&mut self, root: &Path, index: usize) -> Result<(), StorageError> {
        let Some(editor) = self.editors.get_mut(index) else {
            return Ok(());
        };
        let environment = Environment {
            variables: editor.variables(),
        };
        environments::save(root, &editor.name, &environment)?;
        editor.saved = editor.form.to_pairs();
        Ok(())
    }

    pub fn delete(&mut self, root: &Path, index: usize) -> Result<(), StorageError> {
        let Some(name) = self.editors.get(index).map(|e| e.name.clone()) else {
            return Ok(());
        };
        environments::delete(root, &name)?;
        self.editors.remove(index);
        self.selected = self.selected.min(self.editors.len().saturating_sub(1));
        if self.active.as_deref() == Some(name.as_str()) {
            self.set_active(root, None)?;
        }
        Ok(())
    }

    pub fn selected_editor(&mut self) -> Option<&mut EnvEditor> {
        self.editors.get_mut(self.selected)
    }
}

#[cfg(test)]
mod tests;
