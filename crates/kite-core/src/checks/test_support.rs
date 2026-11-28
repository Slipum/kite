use std::time::Duration;

use crate::model::{Header, Response};

/// Builds a response for tests.
pub fn response(status: u16, headers: &[(&str, &str)], body: &str, millis: u64) -> Response {
    Response {
        status,
        headers: headers
            .iter()
            .map(|(name, value)| Header {
                name: (*name).to_owned(),
                value: (*value).to_owned(),
            })
            .collect(),
        body: body.as_bytes().to_vec(),
        elapsed: Duration::from_millis(millis),
    }
}
