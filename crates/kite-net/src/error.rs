use std::error::Error;
use std::fmt;

/// Everything that can go wrong while sending a request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NetError {
    InvalidUrl(String),
    InvalidHeader(String),
    InvalidBody(String),
    InvalidOptions(String),
    /// DNS failure, connection refused, TLS handshake failure, and similar.
    Connect(String),
    Timeout,
    Cancelled,
    /// Any other failure while sending or receiving.
    Request(String),
}

impl fmt::Display for NetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidUrl(text) => write!(f, "invalid URL: {text}"),
            Self::InvalidHeader(text) => write!(f, "invalid header: {text}"),
            Self::InvalidBody(text) => write!(f, "invalid body: {text}"),
            Self::InvalidOptions(text) => write!(f, "invalid options: {text}"),
            Self::Connect(text) => write!(f, "connection failed: {text}"),
            Self::Timeout => f.write_str("the request timed out"),
            Self::Cancelled => f.write_str("the request was cancelled"),
            Self::Request(text) => write!(f, "request failed: {text}"),
        }
    }
}

impl Error for NetError {}

/// The error and all its causes, joined with `: `. `reqwest` messages are
/// short, the useful detail ("connection refused") is in the causes.
pub fn describe(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(inner) = source {
        text.push_str(": ");
        text.push_str(&inner.to_string());
        source = inner.source();
    }
    text
}

pub fn from_reqwest(error: &reqwest::Error) -> NetError {
    if error.is_timeout() {
        NetError::Timeout
    } else if error.is_connect() {
        NetError::Connect(describe(error))
    } else if error.is_builder() {
        NetError::InvalidUrl(describe(error))
    } else {
        NetError::Request(describe(error))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug)]
    struct Outer(std::io::Error);

    impl fmt::Display for Outer {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("outer")
        }
    }

    impl Error for Outer {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            Some(&self.0)
        }
    }

    #[test]
    fn describe_joins_the_chain_of_causes() {
        let error = Outer(std::io::Error::other("inner"));
        assert_eq!(describe(&error), "outer: inner");
    }

    #[test]
    fn display_is_readable() {
        assert_eq!(NetError::Timeout.to_string(), "the request timed out");
        assert!(
            NetError::InvalidUrl("x".to_owned())
                .to_string()
                .contains("invalid URL")
        );
    }
}
