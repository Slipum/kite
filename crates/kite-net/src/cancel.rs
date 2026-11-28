use tokio::sync::oneshot;

/// Held by the caller. Call [`CancelHandle::cancel`] to stop the request.
#[derive(Debug)]
pub struct CancelHandle(oneshot::Sender<()>);

/// Passed to `send_cancellable`.
#[derive(Debug)]
pub struct CancelToken(oneshot::Receiver<()>);

#[must_use]
pub fn cancel_pair() -> (CancelHandle, CancelToken) {
    let (sender, receiver) = oneshot::channel();
    (CancelHandle(sender), CancelToken(receiver))
}

impl CancelHandle {
    /// Stops the request. Does nothing when it has already finished.
    pub fn cancel(self) {
        let _ = self.0.send(());
    }
}

impl CancelToken {
    /// Completes when the handle cancels. If the handle is dropped without
    /// cancelling, it never completes, so a forgotten handle cancels nothing.
    pub(crate) async fn cancelled(self) {
        if self.0.await.is_err() {
            std::future::pending::<()>().await;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use kite_core::model::{Body, Method, Request};

    use super::*;
    use crate::test_server::{Reply, serve};
    use crate::{Client, NetError, NetOptions, build_client, send_cancellable};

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

    fn client() -> Client {
        build_client(&NetOptions::default()).unwrap()
    }

    #[tokio::test]
    async fn cancel_stops_a_running_request() {
        let url = serve(vec![Reply::ok("late").delayed(5000)]).await;
        let (handle, token) = cancel_pair();
        let task =
            tokio::spawn(async move { send_cancellable(&client(), &request(&url), token).await });
        tokio::time::sleep(Duration::from_millis(100)).await;
        handle.cancel();
        assert_eq!(task.await.unwrap(), Err(NetError::Cancelled));
    }

    #[tokio::test]
    async fn cancel_after_completion_does_nothing() {
        let url = serve(vec![Reply::ok("x")]).await;
        let (handle, token) = cancel_pair();
        let result = send_cancellable(&client(), &request(&url), token).await;
        handle.cancel();
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn dropped_handle_does_not_cancel() {
        let url = serve(vec![Reply::ok("x")]).await;
        let (handle, token) = cancel_pair();
        drop(handle);
        let result = send_cancellable(&client(), &request(&url), token).await;
        assert!(result.is_ok());
    }
}
