use std::time::Duration;

use super::Header;

/// A received HTTP response. Never stored on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub headers: Vec<Header>,
    pub body: Vec<u8>,
    pub elapsed: Duration,
}

impl Response {
    /// Value of the first header with this name, compared case-insensitively.
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|header| header.name.eq_ignore_ascii_case(name))
            .map(|header| header.value.as_str())
    }

    /// The body as text, or `None` when it is not valid UTF-8.
    #[must_use]
    pub fn body_text(&self) -> Option<&str> {
        std::str::from_utf8(&self.body).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn response(body: Vec<u8>) -> Response {
        Response {
            status: 200,
            headers: vec![Header {
                name: "Content-Type".to_owned(),
                value: "text/plain".to_owned(),
            }],
            body,
            elapsed: Duration::from_millis(5),
        }
    }

    #[test]
    fn finds_header_ignoring_case() {
        assert_eq!(
            response(Vec::new()).header("content-type"),
            Some("text/plain")
        );
    }

    #[test]
    fn missing_header_is_none() {
        assert_eq!(response(Vec::new()).header("x-none"), None);
    }

    #[test]
    fn body_text_for_utf8_and_binary() {
        assert_eq!(response(b"hi".to_vec()).body_text(), Some("hi"));
        assert_eq!(response(vec![0xff, 0xfe]).body_text(), None);
    }
}
