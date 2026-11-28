use std::time::Duration;

use crate::error::NetError;

/// Network settings applied when the client is built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetOptions {
    /// Total time for one request, including reading the body.
    pub timeout: Duration,
    pub follow_redirects: bool,
    /// Turn off only for local test servers with self-signed certificates.
    pub verify_tls: bool,
    /// Proxy URL for all requests. `None` uses the system proxy settings.
    pub proxy: Option<String>,
}

impl Default for NetOptions {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(30),
            follow_redirects: true,
            verify_tls: true,
            proxy: None,
        }
    }
}

impl NetOptions {
    pub fn validate(&self) -> Result<(), NetError> {
        if self.timeout.is_zero() {
            return Err(NetError::InvalidOptions(
                "timeout must be greater than zero".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid() {
        assert_eq!(NetOptions::default().validate(), Ok(()));
    }

    #[test]
    fn zero_timeout_is_rejected() {
        let options = NetOptions {
            timeout: Duration::ZERO,
            ..NetOptions::default()
        };
        assert!(matches!(
            options.validate(),
            Err(NetError::InvalidOptions(_))
        ));
    }
}
