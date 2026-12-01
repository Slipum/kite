use std::path::PathBuf;
use std::time::Instant;

use eframe::egui;
use kite_core::model::Request;
use kite_core::variables::{VariableError, Variables, resolve_request};
use kite_net::{NetError, NetOptions};

use crate::panels::request_panel::LeftTab;
use crate::request_form::RequestForm;
use crate::response_view::{MAX_SHOWN_BYTES, ResponseView};
use crate::worker::{Job, Worker};

/// What the response area of a tab shows.
pub enum ResponseState {
    Empty,
    Sending,
    Done(Box<ResponseView>),
    Failed(String),
}

/// One open request: its editor, its file (if saved), and its latest response.
pub struct TabState {
    /// The request file. `None` for a request that was never saved.
    pub path: Option<PathBuf>,
    pub form: RequestForm,
    pub left_tab: LeftTab,
    pub job: Option<Job>,
    pub state: ResponseState,
    /// When the tab first had unsaved changes; used by autosave.
    pub dirty_since: Option<Instant>,
    saved: Request,
}

impl TabState {
    fn with(path: Option<PathBuf>, form: RequestForm) -> Self {
        let saved = form.to_request();
        Self {
            path,
            form,
            left_tab: LeftTab::Headers,
            job: None,
            state: ResponseState::Empty,
            dirty_since: None,
            saved,
        }
    }

    /// A new empty request that has no file yet.
    pub fn untitled() -> Self {
        Self::with(None, RequestForm::default())
    }

    pub fn from_file(path: PathBuf, request: &Request) -> Self {
        Self::with(Some(path), RequestForm::from_request(request))
    }

    pub fn title(&self) -> &str {
        &self.form.name
    }

    /// True when the editor differs from what is on disk (or from an empty request).
    pub fn is_dirty(&self) -> bool {
        self.form.to_request() != self.saved
    }

    /// Call after the request was written to `path`.
    pub fn mark_saved(&mut self, path: PathBuf) {
        self.path = Some(path);
        self.saved = self.form.to_request();
        self.dirty_since = None;
    }

    /// The file is gone (deleted): keep the content, but it is no longer saved anywhere.
    pub fn detach(&mut self) {
        self.path = None;
        self.saved = RequestForm::default().to_request();
    }

    /// The request file was renamed: the name changes in the editor and in the saved copy,
    /// so the tab does not look edited.
    pub fn rename_to(&mut self, name: &str) {
        name.clone_into(&mut self.form.name);
        name.clone_into(&mut self.saved.name);
    }

    pub fn is_sending(&self) -> bool {
        self.job.is_some()
    }

    /// The request as it will be sent: variables replaced from `vars`.
    pub fn prepare_request(&self, vars: &Variables) -> Result<Request, VariableError> {
        resolve_request(&self.form.to_request(), vars)
    }

    /// Starts sending. Problems (unknown variable, bad options) end up in `state`.
    pub fn start(
        &mut self,
        worker: &Worker,
        ctx: &egui::Context,
        options: &NetOptions,
        vars: &Variables,
    ) {
        let request = match self.prepare_request(vars) {
            Ok(request) => request,
            Err(error) => {
                self.state = ResponseState::Failed(error.to_string());
                return;
            }
        };
        match worker.start(ctx, options, request) {
            Ok(job) => {
                self.job = Some(job);
                self.state = ResponseState::Sending;
            }
            Err(error) => self.state = ResponseState::Failed(error.to_string()),
        }
    }

    pub fn cancel(&mut self) {
        if let Some(job) = self.job.take() {
            job.cancel.cancel();
        }
        self.state = ResponseState::Failed(NetError::Cancelled.to_string());
    }

    /// Takes the result of a finished request, if any.
    pub fn poll(&mut self) {
        let Some(outcome) = self.job.as_ref().and_then(Job::poll) else {
            return;
        };
        self.job = None;
        self.state = match outcome {
            Ok(response) => {
                ResponseState::Done(Box::new(ResponseView::new(response, MAX_SHOWN_BYTES)))
            }
            Err(error) => ResponseState::Failed(error.to_string()),
        };
    }
}

#[cfg(test)]
mod tests;
