use super::*;
use crate::request_test::request;

fn tabs_with(paths: &[&str]) -> Tabs {
    let mut tabs = Tabs::default();
    for path in paths {
        tabs.open_file(PathBuf::from(path), &request(path));
    }
    tabs
}

#[test]
fn starts_with_one_empty_tab() {
    let tabs = Tabs::default();
    assert_eq!((tabs.items.len(), tabs.active), (1, 0));
}

#[test]
fn new_tab_is_appended_and_activated() {
    let mut tabs = Tabs::default();
    tabs.new_tab();
    assert_eq!((tabs.items.len(), tabs.active), (2, 1));
}

#[test]
fn opening_the_same_file_twice_reuses_its_tab() {
    let mut tabs = tabs_with(&["/p/a.toml", "/p/b.toml"]);
    tabs.open_file(PathBuf::from("/p/a.toml"), &request("a"));
    assert_eq!(tabs.items.len(), 3);
    assert_eq!(tabs.current().path.as_deref(), Some(Path::new("/p/a.toml")));
}

#[test]
fn select_ignores_an_index_out_of_range() {
    let mut tabs = tabs_with(&["/p/a.toml"]);
    tabs.select(9);
    assert_eq!(tabs.active, 1);
}

#[test]
fn closing_a_tab_before_the_active_one_keeps_the_same_tab_active() {
    let mut tabs = tabs_with(&["/p/a.toml", "/p/b.toml"]);
    tabs.close(0);
    assert_eq!(tabs.current().path.as_deref(), Some(Path::new("/p/b.toml")));
}

#[test]
fn closing_the_last_tab_in_the_list_moves_the_selection_back() {
    let mut tabs = tabs_with(&["/p/a.toml", "/p/b.toml"]);
    tabs.close(2);
    assert_eq!(tabs.active, 1);
    assert_eq!(tabs.items.len(), 2);
}

#[test]
fn closing_the_only_tab_leaves_a_fresh_one() {
    let mut tabs = Tabs::default();
    tabs.close(0);
    assert_eq!((tabs.items.len(), tabs.active), (1, 0));
    assert!(tabs.current().path.is_none());
}

#[test]
fn closing_an_unknown_index_changes_nothing() {
    let mut tabs = tabs_with(&["/p/a.toml"]);
    tabs.close(7);
    assert_eq!(tabs.items.len(), 2);
}

#[test]
fn renaming_a_file_updates_its_tab() {
    let mut tabs = tabs_with(&["/p/a.toml"]);
    tabs.path_renamed(Path::new("/p/a.toml"), Path::new("/p/b.toml"));
    assert_eq!(tabs.current().path.as_deref(), Some(Path::new("/p/b.toml")));
}

#[test]
fn renaming_a_folder_updates_tabs_inside_it_only() {
    let mut tabs = tabs_with(&["/p/users/a.toml", "/p/other/b.toml"]);
    tabs.path_renamed(Path::new("/p/users"), Path::new("/p/people"));
    assert_eq!(
        tabs.items[1].path.as_deref(),
        Some(Path::new("/p/people/a.toml"))
    );
    assert_eq!(
        tabs.items[2].path.as_deref(),
        Some(Path::new("/p/other/b.toml"))
    );
}

#[test]
fn deleting_a_folder_detaches_the_tabs_inside() {
    let mut tabs = tabs_with(&["/p/users/a.toml", "/p/b.toml"]);
    tabs.path_deleted(Path::new("/p/users"));
    assert!(tabs.items[1].path.is_none());
    assert!(tabs.items[2].path.is_some());
}

#[test]
fn renaming_a_request_file_updates_the_tab_name_without_making_it_dirty() {
    let mut tabs = tabs_with(&["/p/a.toml"]);
    tabs.request_renamed(Path::new("/p/a.toml"), Path::new("/p/b.toml"), "Renamed");
    assert_eq!(tabs.current().title(), "Renamed");
    assert!(!tabs.current().is_dirty());
}
