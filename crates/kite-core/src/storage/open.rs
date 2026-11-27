use std::fs;
use std::path::{Path, PathBuf};

use crate::model::Project;

use super::error::{Result, StorageError};
use super::file_name::{ENVIRONMENTS_DIR, PROJECT_FILE};
use super::{toml_file, tree};

/// A project folder that was read from disk.
#[derive(Debug)]
pub struct OpenedProject {
    pub root: PathBuf,
    pub project: Project,
    pub tree: tree::Tree,
}

/// Opens an existing project. A folder without `project.toml` gives `NotAProject`,
/// so the caller can offer to create a project there.
pub fn open_project(root: &Path) -> Result<OpenedProject> {
    if !root.is_dir() {
        return Err(StorageError::NotFound(root.to_path_buf()));
    }
    let file = root.join(PROJECT_FILE);
    if !file.exists() {
        return Err(StorageError::NotAProject(root.to_path_buf()));
    }
    let project: Project = toml_file::read(&file)?;
    let tree = tree::load(root)?;
    Ok(OpenedProject {
        root: root.to_path_buf(),
        project,
        tree,
    })
}

/// Creates `project.toml` and `environments/` in `root`, then opens the project.
pub fn create_project(root: &Path, name: &str) -> Result<OpenedProject> {
    let name = name.trim();
    if name.is_empty() {
        return Err(StorageError::InvalidName("name is empty".to_owned()));
    }
    let file = root.join(PROJECT_FILE);
    if file.exists() {
        return Err(StorageError::AlreadyExists(file));
    }
    let environments = root.join(ENVIRONMENTS_DIR);
    fs::create_dir_all(&environments).map_err(StorageError::io(&environments))?;
    let project = Project {
        name: name.to_owned(),
        description: String::new(),
        active_environment: None,
    };
    toml_file::write(&file, &project)?;
    open_project(root)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::test_support::{PING, write_file};

    #[test]
    fn opens_valid_project() {
        let dir = tempfile::tempdir().unwrap();
        write_file(dir.path(), "project.toml", "name = \"API\"\n");
        write_file(dir.path(), "ping.toml", PING);
        let opened = open_project(dir.path()).unwrap();
        assert_eq!(opened.project.name, "API");
        assert_eq!(opened.tree.nodes.len(), 1);
    }

    #[test]
    fn empty_folder_is_not_a_project() {
        let dir = tempfile::tempdir().unwrap();
        let err = open_project(dir.path()).unwrap_err();
        assert!(matches!(err, StorageError::NotAProject(_)));
    }

    #[test]
    fn missing_folder_is_not_found() {
        let path = tempfile::tempdir().unwrap().path().join("gone");
        assert!(matches!(
            open_project(&path),
            Err(StorageError::NotFound(_))
        ));
    }

    #[test]
    fn broken_project_file_is_parse_error() {
        let dir = tempfile::tempdir().unwrap();
        write_file(dir.path(), "project.toml", "name = ");
        let err = open_project(dir.path()).unwrap_err();
        assert!(matches!(err, StorageError::Parse { .. }));
    }

    #[test]
    fn created_project_can_be_opened() {
        let dir = tempfile::tempdir().unwrap();
        let opened = create_project(dir.path(), " API ").unwrap();
        assert_eq!(opened.project.name, "API");
        assert!(dir.path().join("environments").is_dir());
    }

    #[test]
    fn create_rejects_existing_project_and_empty_name() {
        let dir = tempfile::tempdir().unwrap();
        create_project(dir.path(), "API").unwrap();
        let again = create_project(dir.path(), "API").unwrap_err();
        assert!(matches!(again, StorageError::AlreadyExists(_)));
        let other = tempfile::tempdir().unwrap();
        let empty = create_project(other.path(), "  ").unwrap_err();
        assert!(matches!(empty, StorageError::InvalidName(_)));
    }
}
