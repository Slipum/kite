use std::error::Error;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

/// Everything that can go wrong while touching project files.
#[derive(Debug)]
pub enum StorageError {
    Io { path: PathBuf, source: io::Error },
    Parse { path: PathBuf, message: String },
    InvalidName(String),
    AlreadyExists(PathBuf),
    NotFound(PathBuf),
    NotAProject(PathBuf),
    MoveIntoSelf,
}

pub type Result<T> = std::result::Result<T, StorageError>;

impl StorageError {
    /// Adapter for `map_err`: wraps an I/O error together with the path.
    pub fn io(path: &Path) -> impl FnOnce(io::Error) -> Self + '_ {
        move |source| Self::Io {
            path: path.to_path_buf(),
            source,
        }
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Parse { path, message } => {
                write!(f, "{}: invalid file: {message}", path.display())
            }
            Self::InvalidName(reason) => write!(f, "invalid name: {reason}"),
            Self::AlreadyExists(path) => write!(f, "{} already exists", path.display()),
            Self::NotFound(path) => write!(f, "{} not found", path.display()),
            Self::NotAProject(path) => {
                write!(
                    f,
                    "{} is not a Kite project (no project.toml)",
                    path.display()
                )
            }
            Self::MoveIntoSelf => f.write_str("cannot move a folder into itself"),
        }
    }
}

impl Error for StorageError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_mentions_the_reason() {
        let text = StorageError::InvalidName("name is empty".to_owned()).to_string();
        assert!(text.contains("name is empty"));
    }

    #[test]
    fn io_error_keeps_path_and_source() {
        let path = Path::new("/x/y.toml");
        let err = StorageError::io(path)(io::Error::other("boom"));
        assert!(err.to_string().contains("y.toml"));
        assert!(err.source().is_some());
    }
}
