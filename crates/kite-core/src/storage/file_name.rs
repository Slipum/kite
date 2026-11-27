use super::error::{Result, StorageError};

pub const PROJECT_FILE: &str = "project.toml";
pub const FOLDER_FILE: &str = "folder.toml";
pub const ENVIRONMENTS_DIR: &str = "environments";

/// Stems that would clash with files and folders Kite owns.
const RESERVED: [&str; 3] = ["project", "folder", "environments"];

/// Turns a display name into a safe file stem: `Get user` becomes `get-user`.
///
/// Rejects empty names, names without any usable character, and reserved stems.
pub fn file_stem(name: &str) -> Result<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(StorageError::InvalidName("name is empty".to_owned()));
    }
    let mapped: String = name.chars().map(stem_char).collect();
    let stem = collapse_dashes(&mapped);
    if stem.is_empty() || RESERVED.contains(&stem.as_str()) {
        return Err(StorageError::InvalidName(format!(
            "`{name}` cannot be used as a file name"
        )));
    }
    Ok(stem)
}

fn stem_char(c: char) -> char {
    if c.is_alphanumeric() || c == '_' {
        c.to_lowercase().next().unwrap_or(c)
    } else {
        '-'
    }
}

fn collapse_dashes(text: &str) -> String {
    text.split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowercases_and_joins_words() {
        assert_eq!(file_stem("Get user").unwrap(), "get-user");
    }

    #[test]
    fn replaces_invalid_characters() {
        assert_eq!(file_stem("a/b\\c:d").unwrap(), "a-b-c-d");
    }

    #[test]
    fn collapses_repeated_separators() {
        assert_eq!(file_stem("  Get  user!! ").unwrap(), "get-user");
    }

    #[test]
    fn keeps_underscore_and_unicode() {
        assert_eq!(file_stem("dev_1 Ünï").unwrap(), "dev_1-ünï");
    }

    #[test]
    fn rejects_empty_name() {
        assert!(matches!(
            file_stem("   "),
            Err(StorageError::InvalidName(_))
        ));
    }

    #[test]
    fn rejects_name_without_usable_characters() {
        assert!(matches!(
            file_stem("???"),
            Err(StorageError::InvalidName(_))
        ));
    }

    #[test]
    fn rejects_reserved_stems() {
        for name in ["Project", "folder", "Environments"] {
            assert!(file_stem(name).is_err(), "{name} must be rejected");
        }
    }
}
