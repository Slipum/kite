use std::time::Instant;

use kite_core::model::{Header, Method, Request, Response};
use reqwest::header::HeaderMap;
use reqwest::{Client, RequestBuilder};

use crate::body::apply_body;
use crate::cancel::CancelToken;
use crate::error::{NetError, from_reqwest};
use crate::headers::apply_headers;
use crate::url::normalize_url;

/// Sends a request whose variables are already resolved.
///
/// Error statuses (4xx, 5xx) are normal responses, not errors.
pub async fn send(client: &Client, request: &Request) -> Result<Response, NetError> {
    let started = Instant::now();
    let builder = build_request(client, request).await?;
    let response = builder.send().await.map_err(|error| from_reqwest(&error))?;
    read_response(response, started).await
}

/// Like [`send`], but stops with `NetError::Cancelled` when the token fires.
pub async fn send_cancellable(
    client: &Client,
    request: &Request,
    token: CancelToken,
) -> Result<Response, NetError> {
    tokio::select! {
        result = send(client, request) => result,
        () = token.cancelled() => Err(NetError::Cancelled),
    }
}

async fn build_request(client: &Client, request: &Request) -> Result<RequestBuilder, NetError> {
    let url = normalize_url(&request.url)?;
    let builder = client.request(to_reqwest(request.method), url);
    let builder = apply_headers(builder, &request.headers)?;
    apply_body(builder, &request.body, &request.headers).await
}

async fn read_response(
    response: reqwest::Response,
    started: Instant,
) -> Result<Response, NetError> {
    let status = response.status().as_u16();
    let headers = collect_headers(response.headers());
    let body = response
        .bytes()
        .await
        .map_err(|error| from_reqwest(&error))?;
    Ok(Response {
        status,
        headers,
        body: body.to_vec(),
        elapsed: started.elapsed(),
    })
}

fn collect_headers(map: &HeaderMap) -> Vec<Header> {
    map.iter()
        .map(|(name, value)| Header {
            name: name.as_str().to_owned(),
            value: String::from_utf8_lossy(value.as_bytes()).into_owned(),
        })
        .collect()
}

pub fn to_reqwest(method: Method) -> reqwest::Method {
    match method {
        Method::Get => reqwest::Method::GET,
        Method::Post => reqwest::Method::POST,
        Method::Put => reqwest::Method::PUT,
        Method::Patch => reqwest::Method::PATCH,
        Method::Delete => reqwest::Method::DELETE,
        Method::Head => reqwest::Method::HEAD,
        Method::Options => reqwest::Method::OPTIONS,
    }
}

#[cfg(test)]
mod tests;
