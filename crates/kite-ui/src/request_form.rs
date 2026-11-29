use kite_core::model::{Body, BodyKind, Method, Request};

use crate::headers_form::HeadersForm;

/// What the user is editing in the request panes.
pub struct RequestForm {
    pub method: Method,
    pub url: String,
    pub headers: HeadersForm,
    pub body_kind: BodyKind,
    pub body: String,
}

impl Default for RequestForm {
    fn default() -> Self {
        Self {
            method: Method::Get,
            url: String::new(),
            headers: HeadersForm::default(),
            body_kind: BodyKind::None,
            body: String::new(),
        }
    }
}

impl RequestForm {
    pub fn to_request(&self) -> Request {
        Request {
            name: "Quick request".to_owned(),
            description: String::new(),
            method: self.method,
            url: self.url.clone(),
            headers: self.headers.to_headers(),
            body: Body {
                kind: self.body_kind,
                content: self.body.clone(),
            },
            checks: Vec::new(),
        }
    }
}

/// Placeholder text for the body editor, showing the expected format.
pub const fn body_hint(kind: BodyKind) -> &'static str {
    match kind {
        BodyKind::None => "",
        BodyKind::Raw => "Plain text",
        BodyKind::Json => "{ \"key\": \"value\" }",
        BodyKind::Urlencoded => "key=value&other=value",
        BodyKind::Multipart => "name=value\nupload=@/path/to/file",
        BodyKind::File => "/path/to/file",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::headers_form::HeaderRow;

    #[test]
    fn form_converts_to_request() {
        let mut form = RequestForm {
            method: Method::Post,
            url: "http://x".to_owned(),
            body_kind: BodyKind::Json,
            body: "{}".to_owned(),
            ..RequestForm::default()
        };
        form.headers.rows = vec![HeaderRow {
            enabled: true,
            key: "A".to_owned(),
            value: "1".to_owned(),
        }];
        let request = form.to_request();
        assert_eq!(request.method, Method::Post);
        assert_eq!(request.url, "http://x");
        assert_eq!(request.headers.len(), 1);
        assert_eq!(request.body.kind, BodyKind::Json);
    }

    #[test]
    fn default_form_has_no_headers() {
        assert!(RequestForm::default().to_request().headers.is_empty());
    }

    #[test]
    fn every_body_kind_with_content_has_a_hint() {
        for kind in BodyKind::ALL {
            assert_eq!(
                body_hint(kind).is_empty(),
                kind == BodyKind::None,
                "{kind:?}"
            );
        }
    }
}
