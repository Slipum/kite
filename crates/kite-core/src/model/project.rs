use serde::{Deserialize, Serialize};

/// Project settings, stored in `project.toml` at the project root.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub active_environment: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_project_with_active_environment() {
        let p: Project = toml::from_str("name = \"API\"\nactive_environment = \"dev\"").unwrap();
        assert_eq!(p.active_environment.as_deref(), Some("dev"));
    }

    #[test]
    fn active_environment_is_optional() {
        let p: Project = toml::from_str("name = \"API\"").unwrap();
        assert_eq!(p.active_environment, None);
    }

    #[test]
    fn rejects_project_without_name() {
        assert!(toml::from_str::<Project>("description = \"x\"").is_err());
    }
}
