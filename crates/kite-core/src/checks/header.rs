use super::Outcome;
use crate::model::Response;

/// Header must exist; when `equals` is given its value must match exactly.
pub fn check(name: &str, equals: Option<&str>, response: &Response) -> Outcome {
    match (response.header(name), equals) {
        (None, _) => Outcome::Fail(format!("header `{name}` is missing")),
        (Some(_), None) => Outcome::Pass,
        (Some(actual), Some(expected)) => Outcome::when(actual == expected, || {
            format!("header `{name}`: expected `{expected}`, got `{actual}`")
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_support::response;
    use super::*;

    fn json_response() -> Response {
        response(200, &[("Content-Type", "application/json")], "", 1)
    }

    #[test]
    fn existing_header_passes() {
        assert_eq!(check("Content-Type", None, &json_response()), Outcome::Pass);
    }

    #[test]
    fn name_is_case_insensitive() {
        assert_eq!(check("content-type", None, &json_response()), Outcome::Pass);
    }

    #[test]
    fn equal_value_passes_and_different_value_fails() {
        let r = json_response();
        assert_eq!(
            check("Content-Type", Some("application/json"), &r),
            Outcome::Pass
        );
        assert!(matches!(
            check("Content-Type", Some("text/html"), &r),
            Outcome::Fail(_)
        ));
    }

    #[test]
    fn value_comparison_is_case_sensitive() {
        let r = json_response();
        assert!(matches!(
            check("Content-Type", Some("Application/Json"), &r),
            Outcome::Fail(_)
        ));
    }

    #[test]
    fn missing_header_fails() {
        assert!(matches!(
            check("X-None", None, &json_response()),
            Outcome::Fail(_)
        ));
    }
}
