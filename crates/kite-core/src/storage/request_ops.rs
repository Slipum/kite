use std::fs;
use std::path::{Path, PathBuf};

use crate::model::Request;

use super::error::{Result, StorageError};
use super::file_name::file_stem;
use super::toml_file;

/// Writes a new request file under `parent`. The request name is kept as typed;
/// the file name is a sanitized version of it.
pub fn create_request(parent: &Path, request: &Request) -> Result<PathBuf> {
    let path = request_path(parent, &request.name)?;
    if path.exists() {
        return Err(StorageError::AlreadyExists(path));
    }
    toml_file::write(&path, request)?;
    Ok(path)
}

/// Renames a request: updates the name inside the file and the file name.
pub fn rename_request(path: &Path, new_name: &str) -> Result<PathBuf> {
    let mut request: Request = toml_file::read(path)?;
    let Some(parent) = path.parent() else {
        return Err(StorageError::NotFound(path.to_path_buf()));
    };
    let target = request_path(parent, new_name)?;
    let moved = target.as_path() != path;
    if moved && target.exists() {
        return Err(StorageError::AlreadyExists(target));
    }
    new_name.trim().clone_into(&mut request.name);
    toml_file::write(&target, &request)?;
    if moved {
        fs::remove_file(path).map_err(StorageError::io(path))?;
    }
    Ok(target)
}

/// Overwrites the request file at `path`. The file name is not changed,
/// even when the request name inside differs from it.
pub fn save_request(path: &Path, request: &Request) -> Result<()> {
    toml_file::write(path, request)
}

fn request_path(parent: &Path, name: &str) -> Result<PathBuf> {
    Ok(parent.join(format!("{}.toml", file_stem(name)?)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Body, Method};

    fn request(name: &str) -> Request {
        Request {
            name: name.to_owned(),
            description: String::new(),
            method: Method::Get,
            url: "http://x".to_owned(),
            headers: Vec::new(),
            body: Body::default(),
            checks: Vec::new(),
        }
    }

    #[test]
    fn creates_request_file() {
        let root = tempfile::tempdir().unwrap();
        let path = create_request(root.path(), &request("Get user")).unwrap();
        assert!(path.ends_with("get-user.toml"));
        assert_eq!(toml_file::read::<Request>(&path).unwrap().name, "Get user");
    }

    #[test]
    fn keeps_original_name_when_file_name_is_sanitized() {
        let root = tempfile::tempdir().unwrap();
        let path = create_request(root.path(), &request("a/b")).unwrap();
        assert!(path.ends_with("a-b.toml"));
        assert_eq!(toml_file::read::<Request>(&path).unwrap().name, "a/b");
    }

    #[test]
    fn rejects_empty_and_duplicate_names() {
        let root = tempfile::tempdir().unwrap();
        let empty = create_request(root.path(), &request(" "));
        assert!(matches!(empty, Err(StorageError::InvalidName(_))));
        create_request(root.path(), &request("Ping")).unwrap();
        let again = create_request(root.path(), &request("ping"));
        assert!(matches!(again, Err(StorageError::AlreadyExists(_))));
    }

    #[test]
    fn renames_file_and_name() {
        let root = tempfile::tempdir().unwrap();
        let path = create_request(root.path(), &request("Ping")).unwrap();
        let renamed = rename_request(&path, "Pong").unwrap();
        assert!(!path.exists());
        assert_eq!(toml_file::read::<Request>(&renamed).unwrap().name, "Pong");
    }

    #[test]
    fn rename_to_existing_request_is_rejected() {
        let root = tempfile::tempdir().unwrap();
        let ping = create_request(root.path(), &request("Ping")).unwrap();
        create_request(root.path(), &request("Pong")).unwrap();
        let result = rename_request(&ping, "Pong");
        assert!(matches!(result, Err(StorageError::AlreadyExists(_))));
    }

    #[test]
    fn rename_with_same_stem_only_updates_the_name() {
        let root = tempfile::tempdir().unwrap();
        let path = create_request(root.path(), &request("ping")).unwrap();
        let renamed = rename_request(&path, "Ping").unwrap();
        assert_eq!(renamed, path);
        assert_eq!(toml_file::read::<Request>(&renamed).unwrap().name, "Ping");
    }

    #[test]
    fn save_request_overwrites_the_file_in_place() {
        let root = tempfile::tempdir().unwrap();
        let path = create_request(root.path(), &request("Ping")).unwrap();
        let mut changed = request("Ping");
        changed.url = "http://changed".to_owned();
        save_request(&path, &changed).unwrap();
        assert_eq!(
            toml_file::read::<Request>(&path).unwrap().url,
            "http://changed"
        );
    }

    #[test]
    fn save_request_into_a_missing_folder_is_an_io_error() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("gone").join("x.toml");
        assert!(matches!(
            save_request(&path, &request("x")),
            Err(StorageError::Io { .. })
        ));
    }
}
