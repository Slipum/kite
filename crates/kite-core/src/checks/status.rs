use super::Outcome;
use crate::model::Response;

pub fn equals(expected: u16, response: &Response) -> Outcome {
    Outcome::when(response.status == expected, || {
        format!("expected status {expected}, got {}", response.status)
    })
}

pub fn in_range(min: u16, max: u16, response: &Response) -> Outcome {
    Outcome::when((min..=max).contains(&response.status), || {
        format!("expected status {min}-{max}, got {}", response.status)
    })
}

#[cfg(test)]
mod tests {
    use super::super::test_support::response;
    use super::*;

    #[test]
    fn equals_passes_and_fails() {
        assert_eq!(equals(200, &response(200, &[], "", 1)), Outcome::Pass);
        assert!(matches!(
            equals(200, &response(404, &[], "", 1)),
            Outcome::Fail(_)
        ));
    }

    #[test]
    fn range_includes_both_ends() {
        assert_eq!(
            in_range(200, 299, &response(200, &[], "", 1)),
            Outcome::Pass
        );
        assert_eq!(
            in_range(200, 299, &response(299, &[], "", 1)),
            Outcome::Pass
        );
    }

    #[test]
    fn range_fails_outside() {
        assert!(matches!(
            in_range(200, 299, &response(199, &[], "", 1)),
            Outcome::Fail(_)
        ));
        assert!(matches!(
            in_range(200, 299, &response(300, &[], "", 1)),
            Outcome::Fail(_)
        ));
    }
}
