use std::path::PathBuf;

use eframe::Storage;

const AUTOSAVE: &str = "autosave";
const SIDEBAR_WIDTH: &str = "sidebar_width";
const SPLIT_RATIO: &str = "split_ratio";
const LAST_PROJECT: &str = "last_project";

/// What the app remembers between runs. Stored with eframe's key-value storage.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// Save changed requests one second after the last edit.
    pub autosave: bool,
    pub sidebar_width: f32,
    pub split_ratio: f32,
    pub last_project: Option<PathBuf>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            autosave: false,
            sidebar_width: 260.0,
            split_ratio: 0.5,
            last_project: None,
        }
    }
}

impl Settings {
    pub fn load(storage: Option<&dyn Storage>) -> Self {
        match storage {
            Some(storage) => Self::from_lookup(|key| storage.get_string(key)),
            None => Self::default(),
        }
    }

    pub fn save(&self, storage: &mut dyn Storage) {
        for (key, value) in self.to_pairs() {
            storage.set_string(key, value);
        }
    }

    /// Builds settings from a key lookup. Missing or broken values fall back to the defaults.
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Self {
        let default = Self::default();
        Self {
            autosave: get(AUTOSAVE)
                .and_then(|v| v.parse().ok())
                .unwrap_or(default.autosave),
            sidebar_width: number(get(SIDEBAR_WIDTH), default.sidebar_width, 100.0..=2000.0),
            split_ratio: number(get(SPLIT_RATIO), default.split_ratio, 0.0..=1.0),
            last_project: get(LAST_PROJECT)
                .filter(|text| !text.is_empty())
                .map(PathBuf::from),
        }
    }

    pub fn to_pairs(&self) -> Vec<(&'static str, String)> {
        let project = self
            .last_project
            .as_ref()
            .map(|p| p.to_string_lossy().into_owned());
        vec![
            (AUTOSAVE, self.autosave.to_string()),
            (SIDEBAR_WIDTH, self.sidebar_width.to_string()),
            (SPLIT_RATIO, self.split_ratio.to_string()),
            (LAST_PROJECT, project.unwrap_or_default()),
        ]
    }
}

fn number(text: Option<String>, default: f32, allowed: std::ops::RangeInclusive<f32>) -> f32 {
    text.and_then(|t| t.parse::<f32>().ok())
        .filter(|value| value.is_finite() && allowed.contains(value))
        .unwrap_or(default)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn from(pairs: &[(&str, &str)]) -> Settings {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        Settings::from_lookup(|key| map.get(key).cloned())
    }

    #[test]
    fn nothing_stored_gives_the_defaults() {
        assert_eq!(from(&[]), Settings::default());
        assert_eq!(Settings::load(None), Settings::default());
    }

    #[test]
    fn stored_values_are_read_back() {
        let settings = from(&[
            ("autosave", "true"),
            ("sidebar_width", "300"),
            ("split_ratio", "0.4"),
            ("last_project", "/work/api"),
        ]);
        assert!(settings.autosave);
        assert_eq!((settings.sidebar_width, settings.split_ratio), (300.0, 0.4));
        assert_eq!(settings.last_project, Some(PathBuf::from("/work/api")));
    }

    #[test]
    fn broken_or_out_of_range_values_fall_back() {
        let settings = from(&[
            ("autosave", "yes"),
            ("sidebar_width", "wide"),
            ("split_ratio", "7"),
        ]);
        assert_eq!(settings, Settings::default());
        assert!((from(&[("sidebar_width", "NaN")]).sidebar_width - 260.0).abs() < f32::EPSILON);
    }

    #[test]
    fn an_empty_project_path_means_no_project() {
        assert_eq!(from(&[("last_project", "")]).last_project, None);
    }

    #[test]
    fn settings_round_trip_through_their_pairs() {
        let settings = Settings {
            autosave: true,
            sidebar_width: 310.0,
            split_ratio: 0.35,
            last_project: Some(PathBuf::from("/a/b")),
        };
        let pairs: HashMap<&str, String> = settings.to_pairs().into_iter().collect();
        assert_eq!(
            Settings::from_lookup(|key| pairs.get(key).cloned()),
            settings
        );
    }
}
