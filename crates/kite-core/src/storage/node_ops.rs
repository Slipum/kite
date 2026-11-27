use std::fs;
use std::path::{Path, PathBuf};

use super::error::{Result, StorageError};

/// Moves a folder or request file into the folder `to_dir`.
///
/// Paths are compared as given, so pass paths that come from the same tree.
pub fn move_node(from: &Path, to_dir: &Path) -> Result<PathBuf> {
    if from.is_dir() && to_dir.starts_with(from) {
        return Err(StorageError::MoveIntoSelf);
    }
    let Some(name) = from.file_name() else {
        return Err(StorageError::NotFound(from.to_path_buf()));
    };
    let target = to_dir.join(name);
    if target.exists() {
        return Err(StorageError::AlreadyExists(target));
    }
    fs::rename(from, &target).map_err(StorageError::io(from))?;
    Ok(target)
}

/// Deletes a folder with everything inside it, or a single request file.
/// Asking the user for confirmation is the caller's job.
pub fn delete_node(path: &Path) -> Result<()> {
    let result = if path.is_dir() {
        fs::remove_dir_all(path)
    } else if path.is_file() {
        fs::remove_file(path)
    } else {
        return Err(StorageError::NotFound(path.to_path_buf()));
    };
    result.map_err(StorageError::io(path))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::test_support::{PING, write_file};

    #[test]
    fn moves_file_into_folder() {
        let root = tempfile::tempdir().unwrap();
        write_file(root.path(), "ping.toml", PING);
        fs::create_dir(root.path().join("users")).unwrap();
        let target = move_node(&root.path().join("ping.toml"), &root.path().join("users")).unwrap();
        assert!(target.is_file());
        assert!(!root.path().join("ping.toml").exists());
    }

    #[test]
    fn moves_folder_with_contents() {
        let root = tempfile::tempdir().unwrap();
        write_file(root.path(), "a/ping.toml", PING);
        fs::create_dir(root.path().join("b")).unwrap();
        let target = move_node(&root.path().join("a"), &root.path().join("b")).unwrap();
        assert!(target.join("ping.toml").is_file());
    }

    #[test]
    fn rejects_moving_folder_into_itself_or_child() {
        let root = tempfile::tempdir().unwrap();
        let a = root.path().join("a");
        fs::create_dir_all(a.join("child")).unwrap();
        assert!(matches!(move_node(&a, &a), Err(StorageError::MoveIntoSelf)));
        let result = move_node(&a, &a.join("child"));
        assert!(matches!(result, Err(StorageError::MoveIntoSelf)));
    }

    #[test]
    fn rejects_move_onto_existing_name() {
        let root = tempfile::tempdir().unwrap();
        write_file(root.path(), "ping.toml", PING);
        write_file(root.path(), "users/ping.toml", PING);
        let result = move_node(&root.path().join("ping.toml"), &root.path().join("users"));
        assert!(matches!(result, Err(StorageError::AlreadyExists(_))));
    }

    #[test]
    fn deletes_file_and_folder() {
        let root = tempfile::tempdir().unwrap();
        write_file(root.path(), "a/ping.toml", PING);
        delete_node(&root.path().join("a/ping.toml")).unwrap();
        delete_node(&root.path().join("a")).unwrap();
        assert!(!root.path().join("a").exists());
    }

    #[test]
    fn deleting_missing_path_is_not_found() {
        let root = tempfile::tempdir().unwrap();
        let result = delete_node(&root.path().join("gone"));
        assert!(matches!(result, Err(StorageError::NotFound(_))));
    }
}
