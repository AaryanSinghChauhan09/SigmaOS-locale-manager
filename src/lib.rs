//! SigmaOS locale manager.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug)]
pub enum LocaleError { InvalidLocale(String), }
impl fmt::Display for LocaleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self { Self::InvalidLocale(e) => write!(f, "invalid locale: {e}"), }
    }
}
impl std::error::Error for LocaleError {}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Locale { pub id: String, pub name: String, pub code: String, }

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LocaleConfig { pub current: String, pub locales: BTreeMap<String, Locale> }

impl LocaleConfig {
    pub fn new() -> Self { Self { current: "en_US.UTF-8".to_string(), locales: BTreeMap::new() } }
    pub fn add_locale(&mut self, locale: Locale) -> Result<(), LocaleError> {
        if locale.name.is_empty() || locale.code.is_empty() { return Err(LocaleError::InvalidLocale("name or code empty".into())); }
        self.locales.insert(locale.id.clone(), locale);
        Ok(())
    }
    pub fn list_locales(&self) -> Vec<&Locale> { self.locales.values().collect() }
    pub fn to_json(&self) -> Result<String, serde_json::Error> { serde_json::to_string_pretty(self) }
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> { serde_json::from_str(s) }
}

#[cfg(test)]
mod tests { use super::*; #[test] fn test_add_locale() { let mut cfg = LocaleConfig::new(); cfg.add_locale(Locale { id: "1".to_string(), name: "English".to_string(), code: "en_US.UTF-8".to_string() }).unwrap(); assert_eq!(cfg.list_locales().len(), 1); } }
