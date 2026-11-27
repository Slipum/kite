use serde::{Deserialize, Serialize};

/// Metadata of a group of requests, stored in `folder.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Folder {
    pub name: String,
    #[serde(default)]
    pub description: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_folder_without_description() {
        let f: Folder = toml::from_str("name = \"Users\"").unwrap();
        assert_eq!(f.description, "");
    }

    #[test]
    fn rejects_folder_without_name() {
        assert!(toml::from_str::<Folder>("description = \"x\"").is_err());
    }
}
