//! Formatting of response bodies for display.

use serde_json::Value;

/// Pretty-prints `text` when it is a JSON document, otherwise returns `None`.
/// Key order is kept as in the original (needs `serde_json` `preserve_order`).
#[must_use]
pub fn pretty_json(text: &str) -> Option<String> {
    let value: Value = serde_json::from_str(text).ok()?;
    serde_json::to_string_pretty(&value).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_an_object_with_indentation() {
        let pretty = pretty_json("{\"a\":{\"b\":1}}").unwrap();
        assert_eq!(pretty, "{\n  \"a\": {\n    \"b\": 1\n  }\n}");
    }

    #[test]
    fn formats_an_array() {
        assert_eq!(pretty_json("[1,2]").unwrap(), "[\n  1,\n  2\n]");
    }

    #[test]
    fn keeps_the_original_key_order() {
        let pretty = pretty_json("{\"b\":1,\"a\":2}").unwrap();
        assert!(pretty.find("\"b\"").unwrap() < pretty.find("\"a\"").unwrap());
    }

    #[test]
    fn scalar_json_is_valid() {
        assert_eq!(pretty_json("42").unwrap(), "42");
    }

    #[test]
    fn invalid_and_empty_text_give_none() {
        assert_eq!(pretty_json("<html>"), None);
        assert_eq!(pretty_json(""), None);
        assert_eq!(pretty_json("{\"a\":"), None);
    }
}
