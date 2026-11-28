use serde::{Deserialize, Serialize};

/// A declarative check on a response, stored in the request file as `[[checks]]`.
///
/// Comparisons with `equals` are text comparisons. For `json_path` the found
/// value is rendered as text first: strings as is, numbers and booleans as
/// written in JSON, null as `null`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Check {
    /// Status code is exactly `equals`.
    Status { equals: u16 },
    /// Status code is between `min` and `max`, both included.
    StatusRange { min: u16, max: u16 },
    /// Header exists, and has the value `equals` when given. Name is case-insensitive.
    Header {
        name: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        equals: Option<String>,
    },
    /// Path such as `data.items[0].id` exists in the JSON body, and equals `equals` when given.
    JsonPath {
        path: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        equals: Option<String>,
    },
    /// Response time is strictly below `under_ms` milliseconds.
    Time { under_ms: u64 },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
    struct Holder {
        checks: Vec<Check>,
    }

    fn parse(body: &str) -> Result<Check, toml::de::Error> {
        let text = format!("[[checks]]\n{body}");
        toml::from_str::<Holder>(&text).map(|h| h.checks[0].clone())
    }

    #[test]
    fn parses_every_kind() {
        assert_eq!(
            parse("kind = \"status\"\nequals = 200").unwrap(),
            Check::Status { equals: 200 }
        );
        assert_eq!(
            parse("kind = \"status_range\"\nmin = 200\nmax = 299").unwrap(),
            Check::StatusRange { min: 200, max: 299 }
        );
        assert_eq!(
            parse("kind = \"header\"\nname = \"A\"").unwrap(),
            Check::Header {
                name: "A".to_owned(),
                equals: None
            }
        );
        assert_eq!(
            parse("kind = \"json_path\"\npath = \"a.b\"\nequals = \"1\"").unwrap(),
            Check::JsonPath {
                path: "a.b".to_owned(),
                equals: Some("1".to_owned())
            }
        );
        assert_eq!(
            parse("kind = \"time\"\nunder_ms = 500").unwrap(),
            Check::Time { under_ms: 500 }
        );
    }

    #[test]
    fn rejects_unknown_kind() {
        assert!(parse("kind = \"body\"").is_err());
    }

    #[test]
    fn rejects_missing_required_field() {
        assert!(parse("kind = \"status\"").is_err());
    }

    #[test]
    fn rejects_out_of_range_status() {
        assert!(parse("kind = \"status\"\nequals = 70000").is_err());
    }

    #[test]
    fn round_trips_through_toml() {
        let holder = Holder {
            checks: vec![
                Check::Status { equals: 200 },
                Check::Header {
                    name: "A".to_owned(),
                    equals: None,
                },
                Check::JsonPath {
                    path: "a".to_owned(),
                    equals: Some("x".to_owned()),
                },
            ],
        };
        let text = toml::to_string(&holder).unwrap();
        assert_eq!(toml::from_str::<Holder>(&text).unwrap(), holder);
    }
}
