//! Colors and icons that carry meaning: HTTP methods and status classes.

use eframe::egui::Color32;
use kite_core::model::Method;

use super::palette::Palette;
use crate::icons;

pub fn method_color(method: Method, p: &Palette) -> Color32 {
    match method {
        Method::Get => p.success,
        Method::Post => p.info,
        Method::Put => p.warning,
        Method::Patch => p.purple,
        Method::Delete => p.danger,
        Method::Head => p.accent,
        Method::Options => p.text_weak,
    }
}

/// A label that fits in a narrow list: `DEL` for DELETE, `OPT` for OPTIONS.
pub const fn short_label(method: Method) -> &'static str {
    match method {
        Method::Delete => "DEL",
        Method::Options => "OPT",
        other => other.as_str(),
    }
}

/// The first digit of an HTTP status code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusClass {
    Informational,
    Success,
    Redirect,
    ClientError,
    ServerError,
    Unknown,
}

impl StatusClass {
    pub const fn of(status: u16) -> Self {
        match status {
            100..=199 => Self::Informational,
            200..=299 => Self::Success,
            300..=399 => Self::Redirect,
            400..=499 => Self::ClientError,
            500..=599 => Self::ServerError,
            _ => Self::Unknown,
        }
    }

    pub fn color(self, p: &Palette) -> Color32 {
        match self {
            Self::Informational => p.info,
            Self::Success => p.success,
            Self::Redirect => p.accent,
            Self::ClientError => p.warning,
            Self::ServerError | Self::Unknown => p.danger,
        }
    }

    pub const fn icon(self) -> &'static str {
        match self {
            Self::Informational => icons::INFO,
            Self::Success => icons::OK,
            Self::Redirect => icons::REDIRECT,
            Self::ClientError | Self::ServerError | Self::Unknown => icons::ERROR,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn status_class_boundaries() {
        let cases = [
            (99, StatusClass::Unknown),
            (100, StatusClass::Informational),
            (199, StatusClass::Informational),
            (200, StatusClass::Success),
            (299, StatusClass::Success),
            (300, StatusClass::Redirect),
            (399, StatusClass::Redirect),
            (400, StatusClass::ClientError),
            (499, StatusClass::ClientError),
            (500, StatusClass::ServerError),
            (599, StatusClass::ServerError),
            (600, StatusClass::Unknown),
        ];
        for (status, class) in cases {
            assert_eq!(StatusClass::of(status), class, "{status}");
        }
    }

    #[test]
    fn every_method_has_its_own_color_in_both_themes() {
        for p in [Palette::dark(), Palette::light()] {
            let colors: HashSet<Color32> = Method::ALL
                .iter()
                .map(|method| method_color(*method, &p))
                .collect();
            assert_eq!(colors.len(), Method::ALL.len());
        }
    }

    #[test]
    fn errors_use_the_danger_family_and_success_uses_success() {
        let p = Palette::dark();
        assert_eq!(StatusClass::of(200).color(&p), p.success);
        assert_eq!(StatusClass::of(500).color(&p), p.danger);
        assert_eq!(StatusClass::of(200).icon(), icons::OK);
    }

    #[test]
    fn short_labels_are_at_most_five_characters_and_unique() {
        let labels: HashSet<&str> = Method::ALL.iter().map(|m| short_label(*m)).collect();
        assert_eq!(labels.len(), Method::ALL.len());
        assert!(labels.iter().all(|label| label.len() <= 5));
        assert_eq!(short_label(Method::Delete), "DEL");
    }
}
