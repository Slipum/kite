use std::sync::mpsc;

use kite_core::model::Response;
use kite_net::cancel_pair;

use super::*;

fn vars(pairs: &[(&str, &str)]) -> Variables {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect()
}

fn saved_tab() -> TabState {
    let mut tab = TabState::untitled();
    tab.form.url = "http://x".to_owned();
    tab.mark_saved(PathBuf::from("/p/a.toml"));
    tab
}

#[test]
fn a_new_tab_is_clean_and_has_no_file() {
    let tab = TabState::untitled();
    assert!(!tab.is_dirty() && tab.path.is_none());
}

#[test]
fn editing_makes_a_tab_dirty_and_saving_cleans_it() {
    let mut tab = saved_tab();
    assert!(!tab.is_dirty());
    tab.form.url.push_str("/more");
    assert!(tab.is_dirty());
    tab.mark_saved(PathBuf::from("/p/a.toml"));
    assert!(!tab.is_dirty());
}

#[test]
fn a_tab_opened_from_a_file_is_clean_even_with_headers() {
    let mut form = RequestForm::default();
    form.headers.rows[0].key = "A".to_owned();
    let request = form.to_request();
    assert!(!TabState::from_file(PathBuf::from("/p/a.toml"), &request).is_dirty());
}

#[test]
fn a_detached_tab_keeps_its_content_and_counts_as_unsaved() {
    let mut tab = saved_tab();
    tab.detach();
    assert!(tab.path.is_none() && tab.is_dirty());
    assert_eq!(tab.form.url, "http://x");
}

#[test]
fn prepare_request_replaces_variables() {
    let mut tab = TabState::untitled();
    tab.form.url = "{{host}}/users".to_owned();
    let request = tab.prepare_request(&vars(&[("host", "http://h")])).unwrap();
    assert_eq!(request.url, "http://h/users");
}

#[test]
fn prepare_request_names_the_missing_variable() {
    let mut tab = TabState::untitled();
    tab.form.url = "{{host}}".to_owned();
    let error = tab.prepare_request(&vars(&[])).unwrap_err();
    assert_eq!(error, VariableError::Undefined("host".to_owned()));
}

fn tab_with_result(outcome: Result<Response, NetError>) -> TabState {
    let (cancel, _token) = cancel_pair();
    let (sender, receiver) = mpsc::channel();
    sender.send(outcome).unwrap();
    let mut tab = TabState::untitled();
    tab.job = Some(Job { cancel, receiver });
    tab
}

#[test]
fn poll_turns_a_finished_job_into_a_response() {
    let response = Response {
        status: 204,
        headers: Vec::new(),
        body: Vec::new(),
        elapsed: std::time::Duration::ZERO,
    };
    let mut tab = tab_with_result(Ok(response));
    tab.poll();
    assert!(tab.job.is_none() && matches!(tab.state, ResponseState::Done(_)));
}

#[test]
fn poll_turns_an_error_into_a_failed_state() {
    let mut tab = tab_with_result(Err(NetError::Timeout));
    tab.poll();
    assert!(matches!(tab.state, ResponseState::Failed(_)) && !tab.is_sending());
}

#[test]
fn poll_without_a_job_changes_nothing() {
    let mut tab = TabState::untitled();
    tab.poll();
    assert!(matches!(tab.state, ResponseState::Empty));
}

#[test]
fn cancel_drops_the_job_and_reports_it() {
    let mut tab = tab_with_result(Err(NetError::Timeout));
    tab.cancel();
    assert!(!tab.is_sending());
    assert!(matches!(&tab.state, ResponseState::Failed(text) if text.contains("cancelled")));
}

#[test]
fn renaming_changes_the_title_but_not_the_dirty_state() {
    let mut tab = saved_tab();
    tab.rename_to("New name");
    assert_eq!(tab.title(), "New name");
    assert!(!tab.is_dirty());
    tab.form.url.push('x');
    assert!(tab.is_dirty());
}
