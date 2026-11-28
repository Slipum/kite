use kite_core::model::{Body, BodyKind, Header};
use reqwest::RequestBuilder;
use reqwest::header::CONTENT_TYPE;

use crate::error::NetError;
use crate::headers::has_header;
use crate::multipart::build_form;

/// Adds the body to the request. JSON and urlencoded bodies get a default
/// `Content-Type` unless the user set one.
pub async fn apply_body(
    builder: RequestBuilder,
    body: &Body,
    user_headers: &[Header],
) -> Result<RequestBuilder, NetError> {
    let content = body.content.clone();
    match body.kind {
        BodyKind::None => Ok(builder),
        BodyKind::Raw => Ok(builder.body(content)),
        BodyKind::Json => Ok(typed(
            builder.body(content),
            "application/json",
            user_headers,
        )),
        BodyKind::Urlencoded => {
            let content_type = "application/x-www-form-urlencoded";
            Ok(typed(builder.body(content), content_type, user_headers))
        }
        BodyKind::Multipart => Ok(builder.multipart(build_form(&content).await?)),
        BodyKind::File => Ok(builder.body(read_file(&content).await?)),
    }
}

fn typed(builder: RequestBuilder, content_type: &str, user_headers: &[Header]) -> RequestBuilder {
    if has_header(user_headers, "content-type") {
        builder
    } else {
        builder.header(CONTENT_TYPE, content_type)
    }
}

async fn read_file(path: &str) -> Result<Vec<u8>, NetError> {
    let path = path.trim();
    tokio::fs::read(path)
        .await
        .map_err(|error| NetError::InvalidBody(format!("cannot read file `{path}`: {error}")))
}

#[cfg(test)]
mod tests {
    use kite_core::model::{Method, Request};

    use super::*;
    use crate::send::send;
    use crate::test_server::{Reply, serve};
    use crate::{NetOptions, build_client};

    async fn echo(body: Body, headers: Vec<Header>) -> Result<String, NetError> {
        let url = serve(vec![Reply::echo()]).await;
        let request = Request {
            name: "t".to_owned(),
            description: String::new(),
            method: Method::Post,
            url,
            headers,
            body,
            checks: Vec::new(),
        };
        let client = build_client(&NetOptions::default()).unwrap();
        let response = send(&client, &request).await?;
        Ok(String::from_utf8_lossy(&response.body).into_owned())
    }

    fn body(kind: BodyKind, content: &str) -> Body {
        Body {
            kind,
            content: content.to_owned(),
        }
    }

    #[tokio::test]
    async fn none_sends_no_body() {
        let text = echo(Body::default(), Vec::new()).await.unwrap();
        assert!(!text.contains("content-type"));
    }

    #[tokio::test]
    async fn raw_sends_text_without_content_type() {
        let text = echo(body(BodyKind::Raw, "hello"), Vec::new())
            .await
            .unwrap();
        assert!(text.ends_with("hello") && !text.contains("content-type"));
    }

    #[tokio::test]
    async fn json_gets_default_content_type() {
        let text = echo(body(BodyKind::Json, "{\"a\":1}"), Vec::new())
            .await
            .unwrap();
        assert!(text.contains("content-type: application/json") && text.ends_with("{\"a\":1}"));
    }

    #[tokio::test]
    async fn user_content_type_wins() {
        let user = Header {
            name: "Content-Type".to_owned(),
            value: "text/x".to_owned(),
        };
        let text = echo(body(BodyKind::Json, "{}"), vec![user]).await.unwrap();
        assert!(text.contains("content-type: text/x") && !text.contains("application/json"));
    }

    #[tokio::test]
    async fn urlencoded_gets_form_content_type() {
        let text = echo(body(BodyKind::Urlencoded, "a=1&b=2"), Vec::new())
            .await
            .unwrap();
        assert!(text.contains("application/x-www-form-urlencoded") && text.ends_with("a=1&b=2"));
    }

    #[tokio::test]
    async fn file_body_sends_file_contents() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("data.txt");
        std::fs::write(&path, "from file").unwrap();
        let text = echo(body(BodyKind::File, &path.to_string_lossy()), Vec::new())
            .await
            .unwrap();
        assert!(text.ends_with("from file"));
    }

    #[tokio::test]
    async fn missing_file_is_an_invalid_body() {
        let result = echo(body(BodyKind::File, "/no/such/file"), Vec::new()).await;
        assert!(matches!(result, Err(NetError::InvalidBody(_))));
    }

    #[tokio::test]
    async fn multipart_sends_text_and_file_parts() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f.txt");
        std::fs::write(&path, "file data").unwrap();
        let content = format!("a=1\nupload=@{}", path.display());
        let text = echo(body(BodyKind::Multipart, &content), Vec::new())
            .await
            .unwrap();
        assert!(text.contains("multipart/form-data") && text.contains("name=\"a\""));
        assert!(text.contains("filename=\"f.txt\"") && text.contains("file data"));
    }
}
