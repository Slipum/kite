use kite_core::model::Header;
use reqwest::RequestBuilder;
use reqwest::header::{HeaderName, HeaderValue};

use crate::error::NetError;

/// Adds the headers to the request. Duplicate names are all sent,
/// headers with an empty name are ignored.
pub fn apply_headers(
    mut builder: RequestBuilder,
    headers: &[Header],
) -> Result<RequestBuilder, NetError> {
    for header in headers {
        let name = header.name.trim();
        if name.is_empty() {
            continue;
        }
        let parsed_name = HeaderName::from_bytes(name.as_bytes())
            .map_err(|_| NetError::InvalidHeader(format!("`{name}` is not a valid name")))?;
        let value = HeaderValue::from_str(header.value.trim())
            .map_err(|_| NetError::InvalidHeader(format!("invalid value for `{name}`")))?;
        builder = builder.header(parsed_name, value);
    }
    Ok(builder)
}

/// True when the list has a header with this name, ignoring case.
pub fn has_header(headers: &[Header], name: &str) -> bool {
    headers
        .iter()
        .any(|header| header.name.trim().eq_ignore_ascii_case(name))
}

#[cfg(test)]
mod tests {
    use kite_core::model::{Body, Method, Request};

    use super::*;
    use crate::send::send;
    use crate::test_server::{Reply, serve};
    use crate::{NetOptions, build_client};

    fn header(name: &str, value: &str) -> Header {
        Header {
            name: name.to_owned(),
            value: value.to_owned(),
        }
    }

    async fn echo_with(headers: Vec<Header>) -> Result<String, NetError> {
        let url = serve(vec![Reply::echo()]).await;
        let request = Request {
            name: "t".to_owned(),
            description: String::new(),
            method: Method::Get,
            url,
            headers,
            body: Body::default(),
            checks: Vec::new(),
        };
        let client = build_client(&NetOptions::default()).unwrap();
        let response = send(&client, &request).await?;
        Ok(String::from_utf8_lossy(&response.body).into_owned())
    }

    #[tokio::test]
    async fn sends_duplicate_headers_both_times() {
        let text = echo_with(vec![header("X-A", "1"), header("X-A", "2")])
            .await
            .unwrap();
        assert!(text.contains("x-a: 1") && text.contains("x-a: 2"));
    }

    #[tokio::test]
    async fn ignores_headers_with_empty_name() {
        assert!(echo_with(vec![header("  ", "1")]).await.is_ok());
    }

    #[tokio::test]
    async fn rejects_invalid_header_name_and_value() {
        let bad_name = echo_with(vec![header("bad name", "1")]).await;
        assert!(matches!(bad_name, Err(NetError::InvalidHeader(_))));
        let bad_value = echo_with(vec![header("X-A", "line\nbreak")]).await;
        assert!(matches!(bad_value, Err(NetError::InvalidHeader(_))));
    }

    #[test]
    fn has_header_ignores_case() {
        assert!(has_header(&[header("Content-Type", "x")], "content-type"));
        assert!(!has_header(&[], "content-type"));
    }
}
