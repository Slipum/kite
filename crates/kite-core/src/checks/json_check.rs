use serde_json::Value;

use super::{Outcome, json_path};
use crate::model::Response;

/// The path must exist in the JSON body; when `equals` is given the value,
/// rendered as text, must match it exactly.
pub fn check(path: &str, equals: Option<&str>, response: &Response) -> Outcome {
    let segments = match json_path::parse(path) {
        Ok(segments) => segments,
        Err(error) => return Outcome::Fail(format!("invalid path `{path}`: {error}")),
    };
    let Some(text) = response.body_text() else {
        return Outcome::Fail("body is not text".to_owned());
    };
    let Ok(json) = serde_json::from_str::<Value>(text) else {
        return Outcome::Fail("body is not JSON".to_owned());
    };
    let Some(found) = json_path::lookup(&json, &segments) else {
        return Outcome::Fail(format!("path `{path}` not found"));
    };
    equals.map_or(Outcome::Pass, |expected| compare(path, found, expected))
}

fn compare(path: &str, found: &Value, expected: &str) -> Outcome {
    let actual = render(found);
    Outcome::when(actual == expected, || {
        format!("`{path}`: expected `{expected}`, got `{actual}`")
    })
}

fn render(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_support::response;
    use super::*;

    fn body(json: &str) -> Response {
        response(200, &[], json, 1)
    }

    #[test]
    fn existing_path_passes() {
        assert_eq!(
            check("a.b", None, &body(r#"{"a":{"b":null}}"#)),
            Outcome::Pass
        );
    }

    #[test]
    fn equal_scalars_pass() {
        let r = body(r#"{"s":"x","n":42,"b":true,"z":null}"#);
        for (path, expected) in [("s", "x"), ("n", "42"), ("b", "true"), ("z", "null")] {
            assert_eq!(check(path, Some(expected), &r), Outcome::Pass, "{path}");
        }
    }

    #[test]
    fn different_value_fails() {
        let r = body(r#"{"n":42}"#);
        assert!(matches!(check("n", Some("43"), &r), Outcome::Fail(_)));
    }

    #[test]
    fn missing_key_fails() {
        assert!(matches!(
            check("x", None, &body(r#"{"a":1}"#)),
            Outcome::Fail(_)
        ));
    }

    #[test]
    fn non_json_body_fails() {
        let Outcome::Fail(reason) = check("a", None, &body("<html>")) else {
            panic!("must fail");
        };
        assert!(reason.contains("not JSON"));
    }

    #[test]
    fn binary_body_fails() {
        let mut r = body("");
        r.body = vec![0xff, 0xfe];
        assert!(matches!(check("a", None, &r), Outcome::Fail(_)));
    }

    #[test]
    fn invalid_path_fails_with_reason() {
        let Outcome::Fail(reason) = check("a[", None, &body("{}")) else {
            panic!("must fail");
        };
        assert!(reason.contains("invalid path"));
    }
}
