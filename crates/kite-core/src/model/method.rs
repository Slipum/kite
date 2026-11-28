use serde::{Deserialize, Serialize};

/// HTTP method of a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Method {
    Get,
    Post,
    Put,
    Patch,
    Delete,
    Head,
    Options,
}

impl Method {
    /// All methods in the order they are shown to the user.
    pub const ALL: [Self; 7] = [
        Self::Get,
        Self::Post,
        Self::Put,
        Self::Patch,
        Self::Delete,
        Self::Head,
        Self::Options,
    ];

    /// The method as written in a request line and in request files.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Patch => "PATCH",
            Self::Delete => "DELETE",
            Self::Head => "HEAD",
            Self::Options => "OPTIONS",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    struct Holder {
        method: Method,
    }

    fn parse(value: &str) -> Result<Method, toml::de::Error> {
        toml::from_str::<Holder>(&format!("method = \"{value}\"")).map(|h| h.method)
    }

    #[test]
    fn parses_every_method() {
        let all = [
            ("GET", Method::Get),
            ("POST", Method::Post),
            ("PUT", Method::Put),
            ("PATCH", Method::Patch),
            ("DELETE", Method::Delete),
            ("HEAD", Method::Head),
            ("OPTIONS", Method::Options),
        ];
        for (text, expected) in all {
            assert_eq!(parse(text).unwrap(), expected);
        }
    }

    #[test]
    fn rejects_unknown_method() {
        assert!(parse("FETCH").is_err());
    }

    #[test]
    fn rejects_lowercase_method() {
        assert!(parse("get").is_err());
    }

    #[test]
    fn as_str_matches_the_file_format_for_every_method() {
        for method in Method::ALL {
            assert_eq!(parse(method.as_str()).unwrap(), method);
        }
    }
}
