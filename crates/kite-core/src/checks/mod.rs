//! Running declarative checks against a response. One file per check kind.

mod header;
mod json_check;
mod json_path;
mod status;
#[cfg(test)]
mod test_support;
mod time;

use crate::model::{Check, Response};

/// The result of one check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Pass,
    /// The check ran and did not hold. The text says why.
    Fail(String),
    /// No response to check, for example because the request failed.
    Skipped,
}

impl Outcome {
    /// `Pass` when `condition` holds, otherwise `Fail` with the message.
    fn when(condition: bool, message: impl FnOnce() -> String) -> Self {
        if condition {
            Self::Pass
        } else {
            Self::Fail(message())
        }
    }
}

/// A check together with its outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckResult {
    pub check: Check,
    pub outcome: Outcome,
}

/// Runs all checks in order. Pass `None` when the request produced no response:
/// every check is then `Skipped`.
#[must_use]
pub fn run_checks(checks: &[Check], response: Option<&Response>) -> Vec<CheckResult> {
    checks
        .iter()
        .map(|check| CheckResult {
            check: check.clone(),
            outcome: run_one(check, response),
        })
        .collect()
}

fn run_one(check: &Check, response: Option<&Response>) -> Outcome {
    let Some(response) = response else {
        return Outcome::Skipped;
    };
    match check {
        Check::Status { equals } => status::equals(*equals, response),
        Check::StatusRange { min, max } => status::in_range(*min, *max, response),
        Check::Header { name, equals } => header::check(name, equals.as_deref(), response),
        Check::JsonPath { path, equals } => json_check::check(path, equals.as_deref(), response),
        Check::Time { under_ms } => time::under(*under_ms, response),
    }
}

#[cfg(test)]
mod tests {
    use super::test_support::response;
    use super::*;

    #[test]
    fn without_a_response_every_check_is_skipped() {
        let checks = [Check::Status { equals: 200 }, Check::Time { under_ms: 10 }];
        let results = run_checks(&checks, None);
        assert!(results.iter().all(|r| r.outcome == Outcome::Skipped));
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn results_keep_the_order_of_checks() {
        let checks = [Check::Status { equals: 200 }, Check::Status { equals: 404 }];
        let results = run_checks(&checks, Some(&response(200, &[], "", 1)));
        assert_eq!(results[0].outcome, Outcome::Pass);
        assert!(matches!(results[1].outcome, Outcome::Fail(_)));
        assert_eq!(results[1].check, checks[1]);
    }

    #[test]
    fn no_checks_gives_no_results() {
        assert!(run_checks(&[], Some(&response(200, &[], "", 1))).is_empty());
    }
}
