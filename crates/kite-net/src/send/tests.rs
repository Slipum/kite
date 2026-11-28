use kite_core::model::{Method, Request};
use reqwest::Client;

use crate::error::NetError;

#[cfg(test)]
use std::time::Duration;

use kite_core::model::Body;

use crate::test_server::{Reply, closed_url, serve};
use crate::{NetOptions, build_client, send};

fn request(method: Method, url: &str) -> Request {
    Request {
        name: "t".to_owned(),
        description: String::new(),
        method,
        url: url.to_owned(),
        headers: Vec::new(),
        body: Body::default(),
        checks: Vec::new(),
    }
}

fn client() -> Client {
    build_client(&NetOptions::default()).unwrap()
}

#[tokio::test]
async fn returns_status_headers_and_body() {
    let url = serve(vec![Reply::ok("hello").header("X-Test", "1")]).await;
    let response = send(&client(), &request(Method::Get, &url)).await.unwrap();
    assert_eq!(response.status, 200);
    assert_eq!(response.header("x-test"), Some("1"));
    assert_eq!(response.body_text(), Some("hello"));
}

#[tokio::test]
async fn error_statuses_are_normal_responses() {
    for code in [404, 500] {
        let url = serve(vec![Reply::status(code)]).await;
        let response = send(&client(), &request(Method::Get, &url)).await.unwrap();
        assert_eq!(response.status, code);
    }
}

#[tokio::test]
async fn sends_every_method() {
    for method in [
        Method::Get,
        Method::Post,
        Method::Put,
        Method::Patch,
        Method::Delete,
    ] {
        let url = serve(vec![Reply::echo()]).await;
        let response = send(&client(), &request(method, &url)).await.unwrap();
        let text = response.body_text().unwrap().to_owned();
        assert!(
            text.starts_with(&format!("{} /", crate::send::to_reqwest(method))),
            "{text}"
        );
    }
}

#[tokio::test]
async fn head_and_options_get_a_response() {
    for method in [Method::Head, Method::Options] {
        let url = serve(vec![Reply::status(200)]).await;
        let response = send(&client(), &request(method, &url)).await.unwrap();
        assert_eq!(response.status, 200);
    }
}

#[tokio::test]
async fn follows_redirects_when_enabled() {
    let url = serve(vec![Reply::redirect("/final"), Reply::ok("done")]).await;
    let response = send(&client(), &request(Method::Get, &url)).await.unwrap();
    assert_eq!(response.body_text(), Some("done"));
}

#[tokio::test]
async fn returns_the_redirect_when_disabled() {
    let options = NetOptions {
        follow_redirects: false,
        ..NetOptions::default()
    };
    let url = serve(vec![Reply::redirect("/final")]).await;
    let client = build_client(&options).unwrap();
    let response = send(&client, &request(Method::Get, &url)).await.unwrap();
    assert_eq!(response.status, 302);
    assert_eq!(response.header("location"), Some("/final"));
}

#[tokio::test]
async fn url_without_scheme_gets_http() {
    let url = serve(vec![Reply::ok("x")]).await;
    let bare = url.trim_start_matches("http://");
    let response = send(&client(), &request(Method::Get, bare)).await.unwrap();
    assert_eq!(response.status, 200);
}

#[tokio::test]
async fn empty_url_is_rejected_before_sending() {
    let result = send(&client(), &request(Method::Get, "")).await;
    assert!(matches!(result, Err(NetError::InvalidUrl(_))));
}

#[tokio::test]
async fn refused_connection_is_a_connect_error() {
    let url = closed_url().await;
    let result = send(&client(), &request(Method::Get, &url)).await;
    assert!(matches!(result, Err(NetError::Connect(_))), "{result:?}");
}

#[tokio::test]
async fn slow_server_times_out() {
    let options = NetOptions {
        timeout: Duration::from_millis(100),
        ..NetOptions::default()
    };
    let url = serve(vec![Reply::ok("late").delayed(1000)]).await;
    let client = build_client(&options).unwrap();
    let result = send(&client, &request(Method::Get, &url)).await;
    assert_eq!(result, Err(NetError::Timeout));
}
