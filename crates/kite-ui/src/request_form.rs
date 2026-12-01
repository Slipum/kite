use kite_core::model::{Body, BodyKind, Check, Method, Request};

use crate::headers_form::HeadersForm;

/// A request being edited in a tab: everything the request file holds.
/// Checks and the description have no editor yet; they are kept so saving never loses them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestForm {
    pub name: String,
    pub description: String,
    pub method: Method,
    pub url: String,
    pub headers: HeadersForm,
    pub body_kind: BodyKind,
    pub body: String,
    pub checks: Vec<Check>,
}

impl Default for RequestForm {
    fn default() -> Self {
        Self {
            name: "Untitled".to_owned(),
            description: String::new(),
            method: Method::Get,
            url: String::new(),
            headers: HeadersForm::default(),
            body_kind: BodyKind::None,
            body: String::new(),
            checks: Vec::new(),
        }
    }
}

impl RequestForm {
    pub fn from_request(request: &Request) -> Self {
        let pairs = request
            .headers
            .iter()
            .map(|h| (h.name.clone(), h.value.clone()));
        Self {
            name: request.name.clone(),
            description: request.description.clone(),
            method: request.method,
            url: request.url.clone(),
            headers: HeadersForm::from_pairs(pairs),
            body_kind: request.body.kind,
            body: request.body.content.clone(),
            checks: request.checks.clone(),
        }
    }

    pub fn to_request(&self) -> Request {
        Request {
            name: self.name.clone(),
            description: self.description.clone(),
            method: self.method,
            url: self.url.clone(),
            headers: self.headers.to_headers(),
            body: Body {
                kind: self.body_kind,
                content: self.body.clone(),
            },
            checks: self.checks.clone(),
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
    use kite_core::model::Header;

    use super::*;

    fn sample() -> Request {
        Request {
            name: "Get user".to_owned(),
            description: "Returns a user".to_owned(),
            method: Method::Post,
            url: "{{host}}/users".to_owned(),
            headers: vec![Header {
                name: "A".to_owned(),
                value: "1".to_owned(),
            }],
            body: Body {
                kind: BodyKind::Json,
                content: "{}".to_owned(),
            },
            checks: vec![Check::Status { equals: 200 }],
        }
    }

    #[test]
    fn a_request_survives_a_round_trip_through_the_form() {
        let request = sample();
        assert_eq!(RequestForm::from_request(&request).to_request(), request);
    }

    #[test]
    fn checks_and_description_are_kept_although_they_have_no_editor() {
        let form = RequestForm::from_request(&sample());
        assert_eq!(form.checks, vec![Check::Status { equals: 200 }]);
        assert_eq!(form.description, "Returns a user");
    }

    #[test]
    fn loaded_form_ends_with_a_blank_header_row() {
        let form = RequestForm::from_request(&sample());
        assert_eq!(form.headers.rows.len(), 2);
        assert!(form.headers.rows[1].is_blank());
    }

    #[test]
    fn default_form_is_an_untitled_get_without_headers() {
        let request = RequestForm::default().to_request();
        assert_eq!(
            (request.name.as_str(), request.method),
            ("Untitled", Method::Get)
        );
        assert!(request.headers.is_empty() && request.url.is_empty());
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
