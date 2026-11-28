use kite_core::model::Response;
use kite_core::pretty::pretty_json;

/// Largest part of a body shown in the window. The rest is cut off.
pub const MAX_SHOWN_BYTES: usize = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Body,
    Headers,
}

/// A response prepared for display. Text is computed once, not every frame.
pub struct ResponseView {
    pub response: Response,
    /// Body as text, possibly cut at the limit.
    pub text: String,
    /// Formatted JSON, when the whole body is valid JSON.
    pub pretty: Option<String>,
    pub truncated: bool,
    pub tab: Tab,
    pub show_pretty: bool,
}

impl ResponseView {
    pub fn new(response: Response, limit: usize) -> Self {
        let truncated = response.body.len() > limit;
        let text = display_text(&response, limit, truncated);
        let pretty = if truncated { None } else { pretty_json(&text) };
        let show_pretty = pretty.is_some();
        Self {
            response,
            text,
            pretty,
            truncated,
            tab: Tab::Body,
            show_pretty,
        }
    }

    /// The body text for the current Pretty setting.
    pub fn displayed(&self) -> &str {
        match (&self.pretty, self.show_pretty) {
            (Some(pretty), true) => pretty,
            _ => &self.text,
        }
    }

    /// Body size such as `812 B`, `1.5 KB`, `5.0 MB`.
    pub fn size_label(&self) -> String {
        size_label(self.response.body.len())
    }
}

fn display_text(response: &Response, limit: usize, truncated: bool) -> String {
    if !truncated && response.body_text().is_none() {
        return format!("(binary body, {} bytes)", response.body.len());
    }
    let end = response.body.len().min(limit);
    String::from_utf8_lossy(&response.body[..end]).into_owned()
}

fn size_label(bytes: usize) -> String {
    const KB: usize = 1024;
    const MB: usize = KB * 1024;
    if bytes < KB {
        format!("{bytes} B")
    } else if bytes < MB {
        let tenths = bytes * 10 / KB;
        format!("{}.{} KB", tenths / 10, tenths % 10)
    } else {
        let tenths = bytes * 10 / MB;
        format!("{}.{} MB", tenths / 10, tenths % 10)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn response(body: &[u8]) -> Response {
        Response {
            status: 200,
            headers: Vec::new(),
            body: body.to_vec(),
            elapsed: Duration::ZERO,
        }
    }

    #[test]
    fn json_body_gets_a_pretty_version_shown_by_default() {
        let view = ResponseView::new(response(b"{\"a\":1}"), 1000);
        assert!(view.pretty.is_some() && view.show_pretty);
        assert!(view.displayed().contains("\n  \"a\": 1"));
    }

    #[test]
    fn plain_text_has_no_pretty_version() {
        let view = ResponseView::new(response(b"hello"), 1000);
        assert!(view.pretty.is_none() && !view.show_pretty);
        assert_eq!(view.displayed(), "hello");
    }

    #[test]
    fn pretty_can_be_switched_off() {
        let mut view = ResponseView::new(response(b"{\"a\":1}"), 1000);
        view.show_pretty = false;
        assert_eq!(view.displayed(), "{\"a\":1}");
    }

    #[test]
    fn binary_body_is_described_not_shown() {
        let view = ResponseView::new(response(&[0xff, 0xfe]), 1000);
        assert_eq!(view.text, "(binary body, 2 bytes)");
    }

    #[test]
    fn empty_body_is_empty_text() {
        let view = ResponseView::new(response(b""), 1000);
        assert_eq!(view.text, "");
        assert!(!view.truncated);
    }

    #[test]
    fn body_over_the_limit_is_cut_and_not_formatted() {
        let view = ResponseView::new(response(b"{\"a\":\"0123456789\"}"), 8);
        assert!(view.truncated && view.pretty.is_none());
        assert_eq!(view.text.len(), 8);
    }

    #[test]
    fn body_exactly_at_the_limit_is_not_cut() {
        let view = ResponseView::new(response(b"12345"), 5);
        assert!(!view.truncated);
        assert_eq!(view.text, "12345");
    }

    #[test]
    fn size_labels() {
        assert_eq!(size_label(0), "0 B");
        assert_eq!(size_label(1023), "1023 B");
        assert_eq!(size_label(1536), "1.5 KB");
        assert_eq!(size_label(5 * 1024 * 1024), "5.0 MB");
    }
}
