use crate::model::{BodyKind, Request};

use super::text::resolve;
use super::{VariableError, Variables};

/// Returns a copy of `request` with placeholders replaced in the URL,
/// header names and values, and body content.
///
/// The description is left as is. A body of kind `none` is not touched.
pub fn resolve_request(request: &Request, vars: &Variables) -> Result<Request, VariableError> {
    let mut resolved = request.clone();
    resolved.url = resolve(&request.url, vars)?;
    for header in &mut resolved.headers {
        header.name = resolve(&header.name, vars)?;
        header.value = resolve(&header.value, vars)?;
    }
    if request.body.kind != BodyKind::None {
        resolved.body.content = resolve(&request.body.content, vars)?;
    }
    Ok(resolved)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Body, Header, Method};

    fn request() -> Request {
        Request {
            name: "Get".to_owned(),
            description: "uses {{host}}".to_owned(),
            method: Method::Post,
            url: "{{host}}/users".to_owned(),
            headers: vec![Header {
                name: "X-Key".to_owned(),
                value: "{{key}}".to_owned(),
            }],
            body: Body {
                kind: BodyKind::Json,
                content: "{\"id\": \"{{key}}\"}".to_owned(),
            },
            checks: Vec::new(),
        }
    }

    fn vars() -> Variables {
        [("host", "http://x"), ("key", "42")]
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }

    #[test]
    fn resolves_url_headers_and_body() {
        let resolved = resolve_request(&request(), &vars()).unwrap();
        assert_eq!(resolved.url, "http://x/users");
        assert_eq!(resolved.headers[0].value, "42");
        assert_eq!(resolved.body.content, "{\"id\": \"42\"}");
    }

    #[test]
    fn leaves_description_untouched() {
        let resolved = resolve_request(&request(), &vars()).unwrap();
        assert_eq!(resolved.description, "uses {{host}}");
    }

    #[test]
    fn undefined_variable_in_a_header_is_an_error() {
        let mut vars = vars();
        vars.remove("key");
        let result = resolve_request(&request(), &vars);
        assert_eq!(result, Err(VariableError::Undefined("key".to_owned())));
    }

    #[test]
    fn body_of_kind_none_is_not_resolved() {
        let mut req = request();
        req.body = Body {
            kind: BodyKind::None,
            content: "{{unknown}}".to_owned(),
        };
        assert!(resolve_request(&req, &vars()).is_ok());
    }
}
