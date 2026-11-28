use crate::error::NetError;

/// Trims the URL and assumes `http://` when there is no scheme.
pub fn normalize_url(url: &str) -> Result<String, NetError> {
    let url = url.trim();
    if url.is_empty() {
        return Err(NetError::InvalidUrl("URL is empty".to_owned()));
    }
    if url.contains("://") {
        Ok(url.to_owned())
    } else {
        Ok(format!("http://{url}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_url_with_scheme() {
        assert_eq!(normalize_url("https://a.b/c").unwrap(), "https://a.b/c");
    }

    #[test]
    fn adds_http_when_scheme_is_missing() {
        assert_eq!(
            normalize_url("localhost:8080/x").unwrap(),
            "http://localhost:8080/x"
        );
    }

    #[test]
    fn trims_spaces() {
        assert_eq!(normalize_url("  http://a  ").unwrap(), "http://a");
    }

    #[test]
    fn rejects_empty_url() {
        assert!(matches!(normalize_url("   "), Err(NetError::InvalidUrl(_))));
    }
}
