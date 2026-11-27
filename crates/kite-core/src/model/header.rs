use serde::{Deserialize, Serialize};

/// One HTTP header. Duplicate names are allowed and all are sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Header {
    pub name: String,
    pub value: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_header() {
        let h: Header = toml::from_str("name = \"Accept\"\nvalue = \"*/*\"").unwrap();
        assert_eq!(h.name, "Accept");
        assert_eq!(h.value, "*/*");
    }

    #[test]
    fn rejects_header_without_value() {
        assert!(toml::from_str::<Header>("name = \"Accept\"").is_err());
    }
}
