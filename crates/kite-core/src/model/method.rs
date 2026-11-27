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
}
