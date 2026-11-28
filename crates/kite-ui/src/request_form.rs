use kite_core::model::{Body, BodyKind, Header, Method, Request};

/// What the user is editing in the request panel.
pub struct RequestForm {
    pub method: Method,
    pub url: String,
    /// One header per line, `Name: value`.
    pub headers_text: String,
    pub body_kind: BodyKind,
    pub body: String,
}

impl Default for RequestForm {
    fn default() -> Self {
        Self {
            method: Method::Get,
            url: String::new(),
            headers_text: String::new(),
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
            headers: parse_headers(&self.headers_text),
            body: Body {
                kind: self.body_kind,
                content: self.body.clone(),
            },
            checks: Vec::new(),
        }
    }
}

/// Parses lines `Name: value`. Lines without a colon are skipped;
/// the value keeps any further colons.
pub fn parse_headers(text: &str) -> Vec<Header> {
    text.lines()
        .filter_map(|line| {
            let (name, value) = line.split_once(':')?;
            Some(Header {
                name: name.trim().to_owned(),
                value: value.trim().to_owned(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_name_and_value() {
        let headers = parse_headers("Accept: application/json");
        assert_eq!(headers.len(), 1);
        assert_eq!(headers[0].name, "Accept");
        assert_eq!(headers[0].value, "application/json");
    }

    #[test]
    fn value_keeps_further_colons() {
        assert_eq!(parse_headers("Host: a:80")[0].value, "a:80");
    }

    #[test]
    fn skips_lines_without_colon_and_empty_lines() {
        assert!(parse_headers("no colon\n\n").is_empty());
    }

    #[test]
    fn keeps_duplicate_names_in_order() {
        let headers = parse_headers("X: 1\nX: 2");
        assert_eq!(headers.len(), 2);
        assert_eq!(headers[1].value, "2");
    }

    #[test]
    fn form_converts_to_request() {
        let form = RequestForm {
            method: Method::Post,
            url: "http://x".to_owned(),
            headers_text: "A: 1".to_owned(),
            body_kind: BodyKind::Json,
            body: "{}".to_owned(),
        };
        let request = form.to_request();
        assert_eq!(request.method, Method::Post);
        assert_eq!(request.url, "http://x");
        assert_eq!(request.headers.len(), 1);
        assert_eq!(request.body.kind, BodyKind::Json);
    }
}
