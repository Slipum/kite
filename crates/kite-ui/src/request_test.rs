use kite_core::model::{Body, Method, Request};
#[must_use]
pub fn request(name: &str) -> Request {
    Request {
        name: name.to_owned(),
        description: String::new(),
        method: Method::Get,
        url: String::new(),
        headers: Vec::new(),
        body: Body::default(),
        checks: Vec::new(),
    }
}
