use reqwest::redirect::Policy;
use reqwest::{Client, Proxy};

use crate::error::{NetError, describe};
use crate::options::NetOptions;

const MAX_REDIRECTS: usize = 10;
const USER_AGENT: &str = concat!("kite/", env!("CARGO_PKG_VERSION"));

/// Builds an HTTP client from the options. Build it once and reuse it:
/// the client keeps connections alive between requests.
pub fn build_client(options: &NetOptions) -> Result<Client, NetError> {
    options.validate()?;
    let redirect = if options.follow_redirects {
        Policy::limited(MAX_REDIRECTS)
    } else {
        Policy::none()
    };
    let mut builder = Client::builder()
        .user_agent(USER_AGENT)
        .timeout(options.timeout)
        .redirect(redirect)
        .danger_accept_invalid_certs(!options.verify_tls);
    if let Some(url) = &options.proxy {
        builder = builder.proxy(parse_proxy(url)?);
    }
    builder
        .build()
        .map_err(|error| NetError::InvalidOptions(describe(&error)))
}

fn parse_proxy(url: &str) -> Result<Proxy, NetError> {
    Proxy::all(url).map_err(|error| {
        NetError::InvalidOptions(format!("invalid proxy `{url}`: {}", describe(&error)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_with_default_options() {
        assert!(build_client(&NetOptions::default()).is_ok());
    }

    #[test]
    fn builds_with_tls_verification_off_and_redirects_off() {
        let options = NetOptions {
            verify_tls: false,
            follow_redirects: false,
            ..NetOptions::default()
        };
        assert!(build_client(&options).is_ok());
    }

    #[test]
    fn accepts_a_valid_proxy() {
        let options = NetOptions {
            proxy: Some("http://127.0.0.1:8080".to_owned()),
            ..NetOptions::default()
        };
        assert!(build_client(&options).is_ok());
    }

    #[test]
    fn rejects_an_invalid_proxy() {
        let options = NetOptions {
            proxy: Some("http://[::1".to_owned()),
            ..NetOptions::default()
        };
        assert!(matches!(
            build_client(&options),
            Err(NetError::InvalidOptions(_))
        ));
    }

    #[test]
    fn rejects_invalid_options() {
        let options = NetOptions {
            timeout: std::time::Duration::ZERO,
            ..NetOptions::default()
        };
        assert!(build_client(&options).is_err());
    }
}
