use kite_core::model::Header;

/// One line of the headers editor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeaderRow {
    pub enabled: bool,
    pub key: String,
    pub value: String,
}

impl HeaderRow {
    pub fn blank() -> Self {
        Self {
            enabled: true,
            key: String::new(),
            value: String::new(),
        }
    }

    pub fn is_blank(&self) -> bool {
        self.key.trim().is_empty() && self.value.trim().is_empty()
    }

    /// A row is sent when it is switched on and has a name.
    fn is_active(&self) -> bool {
        self.enabled && !self.key.trim().is_empty()
    }
}

/// The headers editor state: key/value rows, always ending with one blank row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeadersForm {
    pub rows: Vec<HeaderRow>,
}

impl Default for HeadersForm {
    fn default() -> Self {
        Self {
            rows: vec![HeaderRow::blank()],
        }
    }
}

impl HeadersForm {
    /// Adds a blank row at the end unless the last row is already blank.
    pub fn ensure_trailing_row(&mut self) {
        if self.rows.last().is_none_or(|row| !row.is_blank()) {
            self.rows.push(HeaderRow::blank());
        }
    }

    pub fn remove(&mut self, index: usize) {
        if index < self.rows.len() {
            self.rows.remove(index);
        }
        self.ensure_trailing_row();
    }

    /// The headers to send: enabled rows with a name, in order, trimmed.
    pub fn to_headers(&self) -> Vec<Header> {
        self.rows
            .iter()
            .filter(|row| row.is_active())
            .map(|row| Header {
                name: row.key.trim().to_owned(),
                value: row.value.trim().to_owned(),
            })
            .collect()
    }

    pub fn active_count(&self) -> usize {
        self.rows.iter().filter(|row| row.is_active()).count()
    }
}

#[cfg(test)]
mod tests {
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
}
