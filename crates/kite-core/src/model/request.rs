use serde::{Deserialize, Serialize};

use super::{Body, Check, Header, Method};

/// One request, stored as one TOML file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Request {
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub method: Method,
    pub url: String,
    #[serde(default)]
    pub headers: Vec<Header>,
    #[serde(default)]
    pub body: Body,
    #[serde(default)]
    pub checks: Vec<Check>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::BodyKind;

    const MINIMAL: &str = "name = \"Ping\"\nmethod = \"GET\"\nurl = \"http://x\"";

    #[test]
    fn parses_minimal_request_with_defaults() {
        let r: Request = toml::from_str(MINIMAL).unwrap();
        assert_eq!(r.description, "");
        assert!(r.headers.is_empty());
        assert!(r.checks.is_empty());
        assert_eq!(r.body.kind, BodyKind::None);
    }

    #[test]
    fn parses_headers_and_body() {
        let text = format!(
            "{MINIMAL}\n[[headers]]\nname = \"A\"\nvalue = \"1\"\n\
             [[headers]]\nname = \"A\"\nvalue = \"2\"\n\
             [body]\nkind = \"json\"\ncontent = \"{{}}\""
        );
        let r: Request = toml::from_str(&text).unwrap();
        assert_eq!(r.headers.len(), 2);
        assert_eq!(r.body.kind, BodyKind::Json);
    }

    #[test]
    fn parses_checks() {
        let text = format!("{MINIMAL}\n[[checks]]\nkind = \"status\"\nequals = 200");
        let r: Request = toml::from_str(&text).unwrap();
        assert_eq!(r.checks, vec![Check::Status { equals: 200 }]);
    }

    #[test]
    fn rejects_missing_required_field() {
        assert!(toml::from_str::<Request>("name = \"Ping\"\nmethod = \"GET\"").is_err());
    }

    #[test]
    fn round_trips_through_toml() {
        let mut r: Request = toml::from_str(MINIMAL).unwrap();
        r.checks.push(Check::Time { under_ms: 300 });
        let text = toml::to_string(&r).unwrap();
        assert_eq!(toml::from_str::<Request>(&text).unwrap(), r);
    }
}
