//! Environments: `environments/<name>.toml` files with variables,
//! and the active environment stored in `project.toml`.

use std::fs;
use std::path::{Path, PathBuf};

use crate::model::{Environment, Project};

use super::error::{Result, StorageError};
use super::file_name::{ENVIRONMENTS_DIR, PROJECT_FILE, file_stem};
use super::toml_file;

/// An environment together with its name (the file name without `.toml`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedEnvironment {
    pub name: String,
    pub environment: Environment,
}

/// All environments of a project. Broken files are skipped and reported in `warnings`.
#[derive(Debug, Default)]
pub struct EnvironmentList {
    pub items: Vec<NamedEnvironment>,
    pub warnings: Vec<String>,
}

/// Reads every environment, sorted by name. A project without the folder has none.
pub fn list(root: &Path) -> Result<EnvironmentList> {
    let dir = root.join(ENVIRONMENTS_DIR);
    let mut result = EnvironmentList::default();
    if !dir.is_dir() {
        return Ok(result);
    }
    let entries = fs::read_dir(&dir).map_err(StorageError::io(&dir))?;
    let mut paths: Vec<PathBuf> = entries
        .filter_map(std::result::Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "toml"))
        .collect();
    paths.sort();
    for path in paths {
        load_one(&path, &mut result);
    }
    Ok(result)
}

fn load_one(path: &Path, result: &mut EnvironmentList) {
    let name = path
        .file_stem()
        .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
    match toml_file::read::<Environment>(path) {
        Ok(environment) => result.items.push(NamedEnvironment { name, environment }),
        Err(error) => result.warnings.push(error.to_string()),
    }
}

/// Writes an environment, creating the folder if needed. The name becomes a safe
/// file name; the stored name is returned (`Dev Server` is stored as `dev-server`).
pub fn save(root: &Path, name: &str, environment: &Environment) -> Result<String> {
    let stem = file_stem(name)?;
    let dir = root.join(ENVIRONMENTS_DIR);
    fs::create_dir_all(&dir).map_err(StorageError::io(&dir))?;
    toml_file::write(&dir.join(format!("{stem}.toml")), environment)?;
    Ok(stem)
}

/// Deletes an environment file.
pub fn delete(root: &Path, name: &str) -> Result<()> {
    let path = root
        .join(ENVIRONMENTS_DIR)
        .join(format!("{}.toml", file_stem(name)?));
    if !path.is_file() {
        return Err(StorageError::NotFound(path));
    }
    fs::remove_file(&path).map_err(StorageError::io(&path))
}

/// Remembers the active environment in `project.toml`. `None` clears it.
pub fn set_active(root: &Path, name: Option<&str>) -> Result<()> {
    let file = root.join(PROJECT_FILE);
    let mut project: Project = toml_file::read(&file)?;
    project.active_environment = name.map(str::to_owned);
    toml_file::write(&file, &project)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::test_support::write_file;

    fn env(pairs: &[(&str, &str)]) -> Environment {
        let variables = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        Environment { variables }
    }

    #[test]
    fn project_without_environments_folder_has_none() {
        let root = tempfile::tempdir().unwrap();
        assert!(list(root.path()).unwrap().items.is_empty());
    }

    #[test]
    fn lists_environments_sorted_by_name() {
        let root = tempfile::tempdir().unwrap();
        write_file(
            root.path(),
            "environments/prod.toml",
            "[variables]\nhost = \"p\"\n",
        );
        write_file(
            root.path(),
            "environments/dev.toml",
            "[variables]\nhost = \"d\"\n",
        );
        let names: Vec<String> = list(root.path())
            .unwrap()
            .items
            .into_iter()
            .map(|e| e.name)
            .collect();
        assert_eq!(names, ["dev", "prod"]);
    }

    #[test]
    fn skips_other_files_and_reports_broken_ones() {
        let root = tempfile::tempdir().unwrap();
        write_file(root.path(), "environments/notes.md", "text");
        write_file(root.path(), "environments/bad.toml", "variables = ");
        write_file(root.path(), "environments/ok.toml", "");
        let result = list(root.path()).unwrap();
        assert_eq!(result.items.len(), 1);
        assert_eq!(result.warnings.len(), 1);
    }

    #[test]
    fn saved_environment_can_be_listed_again() {
        let root = tempfile::tempdir().unwrap();
        let stored = save(root.path(), "Dev Server", &env(&[("host", "x")])).unwrap();
        assert_eq!(stored, "dev-server");
        let items = list(root.path()).unwrap().items;
        assert_eq!(
            items[0],
            NamedEnvironment {
                name: stored,
                environment: env(&[("host", "x")])
            }
        );
    }

    #[test]
    fn save_rejects_empty_and_reserved_names() {
        let root = tempfile::tempdir().unwrap();
        for name in ["", "  ", "folder", "???"] {
            assert!(matches!(
                save(root.path(), name, &env(&[])),
                Err(StorageError::InvalidName(_))
            ));
        }
    }

    #[test]
    fn delete_removes_the_file_and_missing_is_not_found() {
        let root = tempfile::tempdir().unwrap();
        save(root.path(), "dev", &env(&[])).unwrap();
        delete(root.path(), "dev").unwrap();
        assert!(list(root.path()).unwrap().items.is_empty());
        assert!(matches!(
            delete(root.path(), "dev"),
            Err(StorageError::NotFound(_))
        ));
    }

    #[test]
    fn active_environment_is_stored_in_the_project_file() {
        let root = tempfile::tempdir().unwrap();
        write_file(root.path(), "project.toml", "name = \"API\"\n");
        set_active(root.path(), Some("dev")).unwrap();
        let project: Project = toml_file::read(&root.path().join("project.toml")).unwrap();
        assert_eq!(project.active_environment.as_deref(), Some("dev"));
        set_active(root.path(), None).unwrap();
        let project: Project = toml_file::read(&root.path().join("project.toml")).unwrap();
        assert_eq!(project.active_environment, None);
        assert_eq!(project.name, "API");
    }

    #[test]
    fn setting_the_active_environment_needs_a_project_file() {
        let root = tempfile::tempdir().unwrap();
        assert!(set_active(root.path(), Some("dev")).is_err());
    }
}
