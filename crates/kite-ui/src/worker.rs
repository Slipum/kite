use std::sync::mpsc::{self, Receiver, TryRecvError};

use eframe::egui;
use kite_core::model::{Request, Response};
use kite_net::{CancelHandle, NetError, NetOptions, build_client, cancel_pair, send_cancellable};
use tokio::runtime::{Builder, Runtime};

type Outcome = Result<Response, NetError>;

/// A request in flight.
pub struct Job {
    pub cancel: CancelHandle,
    pub receiver: Receiver<Outcome>,
}

impl Job {
    /// The result if the request has finished, otherwise `None`.
    pub fn poll(&self) -> Option<Outcome> {
        match self.receiver.try_recv() {
            Ok(outcome) => Some(outcome),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(NetError::Request(
                "the worker stopped unexpectedly".to_owned(),
            ))),
        }
    }
}

/// Runs requests on background threads so the window never blocks.
pub struct Worker {
    runtime: Runtime,
}

impl Worker {
    pub fn new() -> Self {
        let runtime = Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("cannot start the async runtime");
        Self { runtime }
    }

    /// Starts sending the request. The window is repainted when the result is ready.
    pub fn start(
        &self,
        ctx: &egui::Context,
        options: &NetOptions,
        request: Request,
    ) -> Result<Job, NetError> {
        let client = build_client(options)?;
        let (cancel, token) = cancel_pair();
        let (sender, receiver) = mpsc::channel();
        let ctx = ctx.clone();
        self.runtime.spawn(async move {
            let outcome = send_cancellable(&client, &request, token).await;
            let _ = sender.send(outcome);
            ctx.request_repaint();
        });
        Ok(Job { cancel, receiver })
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use kite_core::model::{Body, Method};

    use super::*;

    fn request(url: &str) -> Request {
        Request {
            name: "t".to_owned(),
            description: String::new(),
            method: Method::Get,
            url: url.to_owned(),
            headers: Vec::new(),
            body: Body::default(),
            checks: Vec::new(),
        }
    }

    #[test]
    fn poll_is_none_until_a_result_arrives() {
        let (cancel, _token) = cancel_pair();
        let (sender, receiver) = mpsc::channel();
        let job = Job { cancel, receiver };
        assert!(job.poll().is_none());
        sender.send(Err(NetError::Timeout)).unwrap();
        assert_eq!(job.poll(), Some(Err(NetError::Timeout)));
    }

    #[test]
    fn poll_reports_a_stopped_worker() {
        let (cancel, _token) = cancel_pair();
        let (sender, receiver) = mpsc::channel::<Outcome>();
        drop(sender);
        let job = Job { cancel, receiver };
        assert!(matches!(job.poll(), Some(Err(NetError::Request(_)))));
    }

    #[test]
    fn refused_connection_comes_back_through_the_job() {
        let worker = Worker::new();
        let job = worker
            .start(
                &egui::Context::default(),
                &NetOptions::default(),
                request("http://127.0.0.1:1"),
            )
            .unwrap();
        let outcome = job.receiver.recv_timeout(Duration::from_secs(10)).unwrap();
        assert!(matches!(outcome, Err(NetError::Connect(_))), "{outcome:?}");
    }

    #[test]
    fn invalid_options_fail_before_starting() {
        let options = NetOptions {
            timeout: Duration::ZERO,
            ..NetOptions::default()
        };
        let result = Worker::new().start(&egui::Context::default(), &options, request("http://x"));
        assert!(matches!(result, Err(NetError::InvalidOptions(_))));
    }
}
