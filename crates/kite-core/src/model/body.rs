use serde::{Deserialize, Serialize};

/// How the request body is interpreted.
///
/// `content` format per kind:
/// - `none`: ignored
/// - `raw`, `json`: the text sent as is
/// - `urlencoded`: `key=value` pairs separated by `&`, already encoded
/// - `multipart`: one part per line, `name=value` or `name=@path/to/file`
/// - `file`: path of the file to send
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BodyKind {
    #[default]
    None,
    Raw,
    Json,
    Urlencoded,
    Multipart,
    File,
}

impl BodyKind {
    /// All kinds in the order they are shown to the user.
    pub const ALL: [Self; 6] = [
        Self::None,
        Self::Raw,
        Self::Json,
        Self::Urlencoded,
        Self::Multipart,
        Self::File,
    ];

    /// Short name for menus.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Raw => "Raw",
            Self::Json => "JSON",
            Self::Urlencoded => "URL-encoded",
            Self::Multipart => "Multipart",
            Self::File => "File",
        }
    }
}

/// Request body: a kind and its text content.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Body {
    pub kind: BodyKind,
    #[serde(default)]
    pub content: String,
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    fn parse(kind: &str) -> Result<Body, toml::de::Error> {
        toml::from_str(&format!("kind = \"{kind}\"\ncontent = \"x\""))
    }

    #[test]
    fn parses_every_kind() {
        let all = [
            ("none", BodyKind::None),
            ("raw", BodyKind::Raw),
            ("json", BodyKind::Json),
            ("urlencoded", BodyKind::Urlencoded),
            ("multipart", BodyKind::Multipart),
            ("file", BodyKind::File),
        ];
        for (text, expected) in all {
            assert_eq!(parse(text).unwrap().kind, expected);
        }
    }

    #[test]
    fn rejects_unknown_kind() {
        assert!(parse("xml").is_err());
    }

    #[test]
    fn content_defaults_to_empty() {
        let body: Body = toml::from_str("kind = \"none\"").unwrap();
        assert_eq!(body.content, "");
    }

    #[test]
    fn every_kind_is_listed_once_with_a_unique_label() {
        let labels: HashSet<&str> = BodyKind::ALL.iter().map(|kind| kind.label()).collect();
        assert_eq!(labels.len(), 6);
    }
}
