//! Saved preferences (PRD FR-12). Stored as one JSON document, so a setting added later simply
//! takes its default in older stores.

use fileverge_engine::{CasePolicy, DEVELOPER_EXCLUSIONS, MAX_CONCURRENCY, Preset, normalize_rules};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const HISTORY_LIMITS: [u32; 4] = [10, 25, 50, 100];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Theme {
    System,
    Light,
    Dark,
}

/// Exclusion rules for each preset. They are edited in Settings and shown before every comparison.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct PresetExclusions {
    pub general: Vec<String>,
    pub backup: Vec<String>,
    pub developer: Vec<String>,
}

impl Default for PresetExclusions {
    fn default() -> Self {
        Self {
            general: Vec::new(),
            backup: Vec::new(),
            developer: DEVELOPER_EXCLUSIONS.iter().map(|r| (*r).to_owned()).collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Settings {
    pub theme: Theme,
    pub default_preset: Preset,
    pub exclusions: PresetExclusions,
    pub case_policy: CasePolicy,
    /// Files verified at the same time.
    pub concurrency: u32,
    /// Comparisons kept in history; older ones are removed when a new one is saved.
    pub history_limit: u32,
    /// Reports list identical files one by one, not just their number.
    pub report_identical_files: bool,
    /// Whether to check for a new version at start; None until the user has been asked.
    pub update_checks: Option<bool>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::System,
            default_preset: Preset::General,
            exclusions: PresetExclusions::default(),
            case_policy: CasePolicy::platform_default(),
            concurrency: 4,
            history_limit: 25,
            report_identical_files: true,
            update_checks: None,
        }
    }
}

impl Settings {
    /// Tidies rules and brings numbers into range, so whatever is stored is valid.
    pub fn normalized(mut self) -> Self {
        for rules in [&mut self.exclusions.general, &mut self.exclusions.backup, &mut self.exclusions.developer] {
            *rules = normalize_rules(rules);
        }
        self.concurrency = self.concurrency.clamp(1, MAX_CONCURRENCY);
        if !HISTORY_LIMITS.contains(&self.history_limit) {
            self.history_limit = Self::default().history_limit;
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_fields_take_their_defaults() {
        let stored: Settings = serde_json::from_str(r#"{ "theme": "dark" }"#).unwrap();
        assert_eq!(stored.theme, Theme::Dark);
        assert_eq!(stored.exclusions.developer.len(), DEVELOPER_EXCLUSIONS.len());
        assert_eq!(stored.history_limit, 25);
    }

    #[test]
    fn stores_from_before_updates_have_not_been_asked() {
        let stored: Settings = serde_json::from_str(r#"{ "theme": "dark" }"#).unwrap();
        assert_eq!(stored.update_checks, None);
    }

    #[test]
    fn an_answer_about_updates_is_kept() {
        let stored: Settings = serde_json::from_str(r#"{ "updateChecks": false }"#).unwrap();
        assert_eq!(stored.update_checks, Some(false));
        assert_eq!(Settings::default().update_checks, None);
    }

    #[test]
    fn normalizing_tidies_rules_and_clamps_numbers() {
        let mut settings = Settings { concurrency: 99, history_limit: 7, ..Settings::default() };
        settings.exclusions.general = vec![" *.tmp ".into(), "".into(), "*.tmp".into()];
        let settings = settings.normalized();
        assert_eq!(settings.exclusions.general, vec!["*.tmp"]);
        assert_eq!(settings.concurrency, MAX_CONCURRENCY);
        assert_eq!(settings.history_limit, 25);
    }
}
