use std::time::Duration;

use kite_net::NetOptions;

/// Network options as edited in the UI.
pub struct OptionsForm {
    pub timeout_secs: u64,
    pub follow_redirects: bool,
    pub verify_tls: bool,
    /// Empty means "use the system proxy".
    pub proxy: String,
}

impl Default for OptionsForm {
    fn default() -> Self {
        Self {
            timeout_secs: 30,
            follow_redirects: true,
            verify_tls: true,
            proxy: String::new(),
        }
    }
}

impl OptionsForm {
    pub fn to_options(&self) -> NetOptions {
        let proxy = self.proxy.trim();
        NetOptions {
            timeout: Duration::from_secs(self.timeout_secs),
            follow_redirects: self.follow_redirects,
            verify_tls: self.verify_tls,
            proxy: (!proxy.is_empty()).then(|| proxy.to_owned()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_form_matches_default_options() {
        assert_eq!(OptionsForm::default().to_options(), NetOptions::default());
    }

    #[test]
    fn empty_or_blank_proxy_means_none() {
        let form = OptionsForm {
            proxy: "   ".to_owned(),
            ..OptionsForm::default()
        };
        assert_eq!(form.to_options().proxy, None);
    }

    #[test]
    fn proxy_is_trimmed() {
        let form = OptionsForm {
            proxy: " http://p:1 ".to_owned(),
            ..OptionsForm::default()
        };
        assert_eq!(form.to_options().proxy.as_deref(), Some("http://p:1"));
    }

    #[test]
    fn flags_and_timeout_are_copied() {
        let form = OptionsForm {
            timeout_secs: 5,
            follow_redirects: false,
            verify_tls: false,
            proxy: String::new(),
        };
        let options = form.to_options();
        assert_eq!(options.timeout, Duration::from_secs(5));
        assert!(!options.follow_redirects && !options.verify_tls);
    }
}
