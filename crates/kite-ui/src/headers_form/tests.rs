use super::*;

fn row(enabled: bool, key: &str, value: &str) -> HeaderRow {
    HeaderRow {
        enabled,
        key: key.to_owned(),
        value: value.to_owned(),
    }
}

fn form(rows: Vec<HeaderRow>) -> HeadersForm {
    HeadersForm { rows }
}

#[test]
fn starts_with_one_blank_row() {
    assert_eq!(HeadersForm::default().rows, vec![HeaderRow::blank()]);
}

#[test]
fn adds_a_blank_row_only_when_the_last_one_is_filled() {
    let mut f = form(vec![row(true, "A", "1")]);
    f.ensure_trailing_row();
    assert_eq!(f.rows.len(), 2);
    f.ensure_trailing_row();
    assert_eq!(f.rows.len(), 2);
}

#[test]
fn empty_form_gets_a_blank_row() {
    let mut f = form(Vec::new());
    f.ensure_trailing_row();
    assert_eq!(f.rows.len(), 1);
}

#[test]
fn sends_enabled_named_rows_in_order_and_trimmed() {
    let f = form(vec![
        row(true, " A ", " 1 "),
        row(true, "A", "2"),
        row(true, "", "x"),
    ]);
    let headers = f.to_headers();
    assert_eq!(headers.len(), 2);
    assert_eq!(
        (headers[0].name.as_str(), headers[0].value.as_str()),
        ("A", "1")
    );
    assert_eq!(headers[1].value, "2");
}

#[test]
fn disabled_rows_are_not_sent_or_counted() {
    let f = form(vec![row(false, "A", "1"), row(true, "B", "2")]);
    assert_eq!(f.to_headers().len(), 1);
    assert_eq!(f.active_count(), 1);
}

#[test]
fn a_row_with_only_a_value_is_not_sent() {
    assert_eq!(form(vec![row(true, " ", "v")]).active_count(), 0);
}

#[test]
fn remove_deletes_the_row_and_keeps_a_trailing_blank() {
    let mut f = form(vec![row(true, "A", "1"), HeaderRow::blank()]);
    f.remove(0);
    assert_eq!(f.rows, vec![HeaderRow::blank()]);
    f.remove(0);
    assert_eq!(f.rows, vec![HeaderRow::blank()]);
}

#[test]
fn remove_out_of_range_changes_nothing() {
    let mut f = form(vec![row(true, "A", "1"), HeaderRow::blank()]);
    f.remove(9);
    assert_eq!(f.rows.len(), 2);
}

#[test]
fn from_pairs_adds_a_trailing_blank_row() {
    let f = HeadersForm::from_pairs([("A".to_owned(), "1".to_owned())]);
    assert_eq!(f.rows.len(), 2);
    assert!(f.rows[1].is_blank());
}

#[test]
fn from_no_pairs_gives_one_blank_row() {
    assert_eq!(HeadersForm::from_pairs(Vec::new()), HeadersForm::default());
}

#[test]
fn pairs_round_trip_without_the_blank_row() {
    let pairs = vec![
        ("A".to_owned(), "1".to_owned()),
        ("B".to_owned(), "2".to_owned()),
    ];
    assert_eq!(HeadersForm::from_pairs(pairs.clone()).to_pairs(), pairs);
}

#[test]
fn to_pairs_skips_disabled_and_nameless_rows() {
    let f = form(vec![
        row(false, "A", "1"),
        row(true, "", "x"),
        row(true, " B ", " 2 "),
    ]);
    assert_eq!(f.to_pairs(), vec![("B".to_owned(), "2".to_owned())]);
}
