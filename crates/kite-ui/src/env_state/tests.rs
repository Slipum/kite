use kite_core::storage::create_project;

use super::*;

fn project() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    create_project(dir.path(), "API").unwrap();
    dir
}

fn set_variable(state: &mut EnvState, index: usize, key: &str, value: &str) {
    let rows = &mut state.editors[index].form.rows;
    rows[0].key = key.to_owned();
    rows[0].value = value.to_owned();
}

#[test]
fn a_project_without_environments_has_none_and_no_variables() {
    let dir = project();
    let state = EnvState::load(dir.path(), None).unwrap();
    assert!(state.editors.is_empty() && state.variables().is_empty());
}

#[test]
fn created_environments_are_sorted_and_the_new_one_is_selected() {
    let dir = project();
    let mut state = EnvState::load(dir.path(), None).unwrap();
    state.create(dir.path(), "prod").unwrap();
    state.create(dir.path(), "dev").unwrap();
    assert_eq!(state.names(), ["dev", "prod"]);
    assert_eq!(state.selected, 0);
}

#[test]
fn creating_a_duplicate_is_rejected() {
    let dir = project();
    let mut state = EnvState::load(dir.path(), None).unwrap();
    state.create(dir.path(), "dev").unwrap();
    assert!(matches!(
        state.create(dir.path(), "Dev"),
        Err(StorageError::AlreadyExists(_))
    ));
    assert_eq!(state.editors.len(), 1);
}

#[test]
fn variables_come_from_the_active_environment_even_before_saving() {
    let dir = project();
    let mut state = EnvState::load(dir.path(), None).unwrap();
    state.create(dir.path(), "dev").unwrap();
    set_variable(&mut state, 0, "host", "http://x");
    assert!(state.variables().is_empty());
    state
        .set_active(dir.path(), Some("dev".to_owned()))
        .unwrap();
    assert_eq!(state.variables()["host"], "http://x");
}

#[test]
fn saved_variables_and_the_active_choice_survive_a_reload() {
    let dir = project();
    let mut state = EnvState::load(dir.path(), None).unwrap();
    state.create(dir.path(), "dev").unwrap();
    set_variable(&mut state, 0, "host", "http://x");
    assert!(state.editors[0].is_dirty());
    state.save(dir.path(), 0).unwrap();
    assert!(!state.editors[0].is_dirty());
    state
        .set_active(dir.path(), Some("dev".to_owned()))
        .unwrap();
    let reloaded = EnvState::load(dir.path(), Some("dev")).unwrap();
    assert_eq!(reloaded.variables()["host"], "http://x");
    assert_eq!(reloaded.active.as_deref(), Some("dev"));
}

#[test]
fn an_unknown_active_name_is_dropped_on_load() {
    let dir = project();
    let state = EnvState::load(dir.path(), Some("ghost")).unwrap();
    assert!(state.active.is_none());
}

#[test]
fn deleting_the_active_environment_clears_it_on_disk_too() {
    let dir = project();
    let mut state = EnvState::load(dir.path(), None).unwrap();
    state.create(dir.path(), "dev").unwrap();
    state
        .set_active(dir.path(), Some("dev".to_owned()))
        .unwrap();
    state.delete(dir.path(), 0).unwrap();
    assert!(state.editors.is_empty() && state.active.is_none());
    assert!(EnvState::load(dir.path(), None).unwrap().editors.is_empty());
}

#[test]
fn disabled_rows_are_not_variables() {
    let dir = project();
    let mut state = EnvState::load(dir.path(), None).unwrap();
    state.create(dir.path(), "dev").unwrap();
    set_variable(&mut state, 0, "host", "x");
    state.editors[0].form.rows[0].enabled = false;
    state
        .set_active(dir.path(), Some("dev".to_owned()))
        .unwrap();
    assert!(state.variables().is_empty());
}

#[test]
fn saving_or_deleting_an_unknown_index_does_nothing() {
    let dir = project();
    let mut state = EnvState::load(dir.path(), None).unwrap();
    assert!(state.save(dir.path(), 3).is_ok() && state.delete(dir.path(), 3).is_ok());
}
