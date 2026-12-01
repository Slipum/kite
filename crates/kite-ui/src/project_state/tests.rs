use super::*;
use crate::request_test::request;
use kite_core::storage::Node;

fn project() -> (tempfile::TempDir, ProjectState) {
    let dir = tempfile::tempdir().unwrap();
    let mut state = ProjectState::default();
    state.create(dir.path(), "API").unwrap();
    (dir, state)
}

fn node_count(state: &ProjectState) -> usize {
    state
        .opened
        .as_ref()
        .map_or(0, |opened| opened.tree.nodes.len())
}

#[test]
fn nothing_is_open_at_first() {
    let state = ProjectState::default();
    assert!(state.root().is_none() && state.opened.is_none());
}

#[test]
fn creating_a_project_opens_it() {
    let (dir, state) = project();
    assert_eq!(state.root(), Some(dir.path()));
    assert_eq!(state.opened.as_ref().unwrap().project.name, "API");
}

#[test]
fn opening_a_plain_folder_fails_so_the_caller_can_offer_to_create_a_project() {
    let dir = tempfile::tempdir().unwrap();
    let mut state = ProjectState::default();
    assert!(matches!(
        state.open(dir.path()),
        Err(StorageError::NotAProject(_))
    ));
    assert!(state.opened.is_none());
}

#[test]
fn created_requests_and_folders_show_up_in_the_tree() {
    let (dir, mut state) = project();
    state.create_request(dir.path(), &request("Ping")).unwrap();
    state.create_folder(dir.path(), "Users").unwrap();
    assert_eq!(node_count(&state), 2);
}

#[test]
fn a_failed_action_leaves_the_project_open() {
    let (dir, mut state) = project();
    state.create_request(dir.path(), &request("Ping")).unwrap();
    assert!(state.create_request(dir.path(), &request("Ping")).is_err());
    assert_eq!(node_count(&state), 1);
}

#[test]
fn renaming_works_for_files_and_folders() {
    let (dir, mut state) = project();
    let file = state.create_request(dir.path(), &request("Ping")).unwrap();
    let folder = state.create_folder(dir.path(), "Users").unwrap();
    assert!(state.rename(&file, "Pong").unwrap().ends_with("pong.toml"));
    assert!(state.rename(&folder, "People").unwrap().ends_with("people"));
}

#[test]
fn deleting_removes_the_node_from_the_tree() {
    let (dir, mut state) = project();
    let file = state.create_request(dir.path(), &request("Ping")).unwrap();
    state.delete(&file).unwrap();
    assert_eq!(node_count(&state), 0);
}

#[test]
fn saving_a_request_updates_the_tree_copy() {
    let (dir, mut state) = project();
    let file = state.create_request(dir.path(), &request("Ping")).unwrap();
    let mut changed = request("Ping");
    changed.url = "http://changed".to_owned();
    state.save_request(&file, &changed).unwrap();
    let nodes = &state.opened.as_ref().unwrap().tree.nodes;
    assert!(matches!(&nodes[0], Node::Request(node) if node.request.url == "http://changed"));
}

#[test]
fn messages_are_marked_as_errors_or_not() {
    let mut state = ProjectState::default();
    state.say("ok");
    assert!(!state.status.as_ref().unwrap().is_error);
    state.complain("bad");
    assert!(state.status.as_ref().unwrap().is_error);
}
