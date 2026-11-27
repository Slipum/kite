use std::fs;
use std::path::{Path, PathBuf};

use crate::model::Folder;

use super::error::{Result, StorageError};
use super::file_name::{FOLDER_FILE, file_stem};
use super::toml_file;

/// Creates a folder under `parent`. The folder name is kept as typed;
/// the directory name is a sanitized version of it.
pub fn create_folder(parent: &Path, name: &str) -> Result<PathBuf> {
    let dir = parent.join(file_stem(name)?);
    if dir.exists() {
        return Err(StorageError::AlreadyExists(dir));
    }
    fs::create_dir(&dir).map_err(StorageError::io(&dir))?;
    save_name(&dir, name.trim())?;
    Ok(dir)
}

/// Renames a folder: moves the directory and updates the name in `folder.toml`.
pub fn rename_folder(dir: &Path, new_name: &str) -> Result<PathBuf> {
    let target = dir.with_file_name(file_stem(new_name)?);
    let moved = target.as_path() != dir;
    if moved && target.exists() {
        return Err(StorageError::AlreadyExists(target));
    }
    if moved {
        fs::rename(dir, &target).map_err(StorageError::io(dir))?;
    }
    save_name(&target, new_name.trim())?;
    Ok(target)
}

fn save_name(dir: &Path, name: &str) -> Result<()> {
    let path = dir.join(FOLDER_FILE);
    let mut meta = if path.exists() {
        toml_file::read::<Folder>(&path)?
    } else {
        Folder {
            name: String::new(),
            description: String::new(),
        }
    };
    name.clone_into(&mut meta.name);
    toml_file::write(&path, &meta)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saved_name(dir: &Path) -> String {
        toml_file::read::<Folder>(&dir.join(FOLDER_FILE))
            .unwrap()
            .name
    }

    #[test]
    fn creates_folder_with_metadata() {
        let root = tempfile::tempdir().unwrap();
        let dir = create_folder(root.path(), "Users").unwrap();
        assert!(dir.ends_with("users"));
        assert_eq!(saved_name(&dir), "Users");
    }

    #[test]
    fn keeps_original_name_when_directory_is_sanitized() {
        let root = tempfile::tempdir().unwrap();
        let dir = create_folder(root.path(), "A/B").unwrap();
        assert!(dir.ends_with("a-b"));
        assert_eq!(saved_name(&dir), "A/B");
    }

    #[test]
    fn rejects_empty_and_duplicate_names() {
        let root = tempfile::tempdir().unwrap();
        assert!(matches!(
            create_folder(root.path(), ""),
            Err(StorageError::InvalidName(_))
        ));
        create_folder(root.path(), "Users").unwrap();
        let again = create_folder(root.path(), "users");
        assert!(matches!(again, Err(StorageError::AlreadyExists(_))));
    }

    #[test]
    fn renames_directory_and_metadata() {
        let root = tempfile::tempdir().unwrap();
        let dir = create_folder(root.path(), "Users").unwrap();
        let renamed = rename_folder(&dir, "Accounts").unwrap();
        assert!(!dir.exists());
        assert_eq!(saved_name(&renamed), "Accounts");
    }

    #[test]
    fn rename_to_existing_folder_is_rejected() {
        let root = tempfile::tempdir().unwrap();
        let users = create_folder(root.path(), "Users").unwrap();
        create_folder(root.path(), "Accounts").unwrap();
        let result = rename_folder(&users, "Accounts");
        assert!(matches!(result, Err(StorageError::AlreadyExists(_))));
    }

    #[test]
    fn rename_with_same_stem_only_updates_the_name() {
        let root = tempfile::tempdir().unwrap();
        let dir = create_folder(root.path(), "users").unwrap();
        let renamed = rename_folder(&dir, "Users").unwrap();
        assert_eq!(renamed, dir);
        assert_eq!(saved_name(&renamed), "Users");
    }
}
