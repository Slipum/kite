use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// A set of variables, stored in `environments/<name>.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Environment {
    #[serde(default)]
    pub variables: BTreeMap<String, String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_variables() {
        let e: Environment = toml::from_str("[variables]\nbase_url = \"http://x\"").unwrap();
        assert_eq!(e.variables["base_url"], "http://x");
    }

    #[test]
    fn empty_file_gives_no_variables() {
        let e: Environment = toml::from_str("").unwrap();
        assert!(e.variables.is_empty());
    }

    #[test]
    fn rejects_non_string_variable() {
        assert!(toml::from_str::<Environment>("[variables]\nport = 80").is_err());
    }
}
