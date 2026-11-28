//! Sending HTTP requests described by `kite-core` types.
//!
//! Typical use: build a client once with [`build_client`], then call [`send`]
//! (or [`send_cancellable`]) for every request.

mod body;
mod cancel;
mod client;
mod error;
mod headers;
mod multipart;
mod options;
mod send;
#[cfg(test)]
mod test_server;
mod url;

pub use cancel::{CancelHandle, CancelToken, cancel_pair};
pub use client::build_client;
pub use error::NetError;
pub use options::NetOptions;
pub use reqwest::Client;
pub use send::{send, send_cancellable};
