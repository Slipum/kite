use std::path::PathBuf;

/// What a dialog asks the user about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DialogKind {
    NewRequest {
        parent: PathBuf,
    },
    NewFolder {
        parent: PathBuf,
    },
    Rename {
        path: PathBuf,
    },
    Delete {
        path: PathBuf,
        name: String,
    },
    /// The chosen folder has no `project.toml`: offer to make it a project.
    CreateProject {
        path: PathBuf,
    },
    /// Save a request that has no file yet, into `parent`.
    SaveRequest {
        parent: PathBuf,
    },
    CloseTab {
        index: usize,
    },
    NewEnvironment,
}

/// A small modal question, with an optional text field and the last error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dialog {
    pub kind: DialogKind,
    pub input: String,
    pub error: Option<String>,
    /// Set once the text field got the keyboard focus.
    pub focused: bool,
}

impl Dialog {
    pub fn new(kind: DialogKind, input: impl Into<String>) -> Self {
        Self {
            kind,
            input: input.into(),
            error: None,
            focused: false,
        }
    }

    pub const fn title(&self) -> &'static str {
        match self.kind {
            DialogKind::NewRequest { .. } => "New request",
            DialogKind::NewFolder { .. } => "New folder",
            DialogKind::Rename { .. } => "Rename",
            DialogKind::Delete { .. } => "Delete",
            DialogKind::CreateProject { .. } => "Create a project here?",
            DialogKind::SaveRequest { .. } => "Save request",
            DialogKind::CloseTab { .. } => "Unsaved changes",
            DialogKind::NewEnvironment => "New environment",
        }
    }

    /// True when the dialog has a text field.
    pub const fn wants_input(&self) -> bool {
        !matches!(
            self.kind,
            DialogKind::Delete { .. } | DialogKind::CloseTab { .. }
        )
    }

    pub const fn confirm_label(&self) -> &'static str {
        match self.kind {
            DialogKind::Delete { .. } => "Delete",
            DialogKind::CloseTab { .. } => "Discard changes",
            DialogKind::Rename { .. } => "Rename",
            DialogKind::SaveRequest { .. } => "Save",
            DialogKind::CreateProject { .. } => "Create project",
            _ => "Create",
        }
    }

    /// Destructive dialogs get a warning-colored confirm button.
    pub const fn is_destructive(&self) -> bool {
        matches!(
            self.kind,
            DialogKind::Delete { .. } | DialogKind::CloseTab { .. }
        )
    }

    /// Explanation shown above the field (or instead of it).
    pub fn message(&self) -> String {
        match &self.kind {
            DialogKind::Delete { name, .. } => format!("Delete \"{name}\"? This cannot be undone."),
            DialogKind::CloseTab { .. } => {
                "This request has changes that are not saved.".to_owned()
            }
            DialogKind::CreateProject { path } => {
                format!(
                    "{} is not a Kite project yet. Project name:",
                    path.display()
                )
            }
            DialogKind::NewRequest { .. } | DialogKind::SaveRequest { .. } => {
                "Request name:".to_owned()
            }
            DialogKind::NewFolder { .. } => "Folder name:".to_owned(),
            DialogKind::Rename { .. } => "New name:".to_owned(),
            DialogKind::NewEnvironment => "Environment name:".to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds() -> Vec<DialogKind> {
        let p = PathBuf::from("/p");
        vec![
            DialogKind::NewRequest { parent: p.clone() },
            DialogKind::NewFolder { parent: p.clone() },
            DialogKind::Rename { path: p.clone() },
            DialogKind::Delete {
                path: p.clone(),
                name: "Ping".to_owned(),
            },
            DialogKind::CreateProject { path: p.clone() },
            DialogKind::SaveRequest { parent: p },
            DialogKind::CloseTab { index: 0 },
            DialogKind::NewEnvironment,
        ]
    }

    #[test]
    fn every_dialog_has_a_title_a_button_and_a_message() {
        for kind in kinds() {
            let dialog = Dialog::new(kind, "");
            assert!(!dialog.title().is_empty() && !dialog.confirm_label().is_empty());
            assert!(!dialog.message().is_empty());
        }
    }

    #[test]
    fn only_questions_without_a_name_have_no_text_field() {
        for kind in kinds() {
            let confirm_only = matches!(
                kind,
                DialogKind::Delete { .. } | DialogKind::CloseTab { .. }
            );
            assert_eq!(Dialog::new(kind, "").wants_input(), !confirm_only);
        }
    }

    #[test]
    fn only_delete_and_discard_are_destructive() {
        let destructive: Vec<bool> = kinds()
            .into_iter()
            .map(|k| Dialog::new(k, "").is_destructive())
            .collect();
        assert_eq!(
            destructive,
            [false, false, false, true, false, false, true, false]
        );
    }

    #[test]
    fn the_delete_message_names_what_is_deleted() {
        let kind = DialogKind::Delete {
            path: PathBuf::from("/p/a.toml"),
            name: "Ping".to_owned(),
        };
        assert!(Dialog::new(kind, "").message().contains("\"Ping\""));
    }

    #[test]
    fn a_new_dialog_has_no_error_and_keeps_the_prefilled_text() {
        let dialog = Dialog::new(DialogKind::NewEnvironment, "dev");
        assert!(dialog.error.is_none());
        assert_eq!(dialog.input, "dev");
    }
}
