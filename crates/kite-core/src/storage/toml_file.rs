use std::fs;
use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;

use super::error::{Result, StorageError};

/// Reads and parses one TOML file.
pub fn read<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let text = fs::read_to_string(path).map_err(StorageError::io(path))?;
    toml::from_str(&text).map_err(|error| parse_error(path, &error))
}

/// Serializes a value and writes it to a TOML file, replacing the file.
pub fn write<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let text = toml::to_string(value).map_err(|error| parse_error(path, &error))?;
    fs::write(path, text).map_err(StorageError::io(path))
}

fn parse_error(path: &Path, error: &impl ToString) -> StorageError {
    StorageError::Parse {
        path: path.to_path_buf(),
        message: error.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Folder;

    fn folder() -> Folder {
        Folder {
            name: "Users".to_owned(),
            description: String::new(),
        }
    }

    #[test]
    fn write_then_read_gives_same_value() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("folder.toml");
        write(&path, &folder()).unwrap();
        assert_eq!(read::<Folder>(&path).unwrap(), folder());
    }

    #[test]
    fn missing_file_is_io_error() {
        let path = tempfile::tempdir().unwrap().path().join("nope.toml");
        assert!(matches!(
            read::<Folder>(&path),
            Err(StorageError::Io { .. })
        ));
    }

    #[test]
    fn broken_file_is_parse_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bad.toml");
        std::fs::write(&path, "name = ").unwrap();
        assert!(matches!(
            read::<Folder>(&path),
            Err(StorageError::Parse { .. })
        ));
    }
}
