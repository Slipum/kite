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

    /// Builds the editor from (key, value) pairs, with a blank row at the end.
    pub fn from_pairs(pairs: impl IntoIterator<Item = (String, String)>) -> Self {
        let rows = pairs.into_iter().map(|(key, value)| HeaderRow {
            enabled: true,
            key,
            value,
        });
        let mut form = Self {
            rows: rows.collect(),
        };
        form.ensure_trailing_row();
        form
    }

    /// The enabled rows with a name as (key, value) pairs, in order, trimmed.
    pub fn to_pairs(&self) -> Vec<(String, String)> {
        let active = self.rows.iter().filter(|row| row.is_active());
        active
            .map(|row| (row.key.trim().to_owned(), row.value.trim().to_owned()))
            .collect()
    }

    pub fn active_count(&self) -> usize {
        self.rows.iter().filter(|row| row.is_active()).count()
    }
}

#[cfg(test)]
mod tests;
