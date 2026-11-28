use super::Outcome;
use crate::model::Response;

/// The response time must be strictly below `limit_ms`.
pub fn under(limit_ms: u64, response: &Response) -> Outcome {
    let elapsed = response.elapsed.as_millis();
    Outcome::when(elapsed < u128::from(limit_ms), || {
        format!("took {elapsed} ms, limit is {limit_ms} ms")
    })
}

#[cfg(test)]
mod tests {
    use super::super::test_support::response;
    use super::*;

    #[test]
    fn faster_than_limit_passes() {
        assert_eq!(under(100, &response(200, &[], "", 99)), Outcome::Pass);
    }

    #[test]
    fn exactly_at_limit_fails() {
        assert!(matches!(
            under(100, &response(200, &[], "", 100)),
            Outcome::Fail(_)
        ));
    }

    #[test]
    fn slower_than_limit_fails() {
        assert!(matches!(
            under(100, &response(200, &[], "", 250)),
            Outcome::Fail(_)
        ));
    }
}
