//! SigmaOS locale manager.
//!
//! Locale registry, POSIX-locale validation, fallback-chain resolution
//! (`zh_Hant_TW.UTF-8` → `zh_Hant` → `zh` → `C`), and candidate
//! negotiation for picking the best available locale.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

/// Errors from the locale manager.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocaleError {
    /// Locale name or code was empty.
    EmptyField,
    /// Locale code failed POSIX validation.
    InvalidLocale(String),
    /// Requested locale is not registered.
    UnknownLocale(String),
}

impl fmt::Display for LocaleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyField => write!(f, "locale name or code is empty"),
            Self::InvalidLocale(e) => write!(f, "invalid locale: {e}"),
            Self::UnknownLocale(e) => write!(f, "unknown locale: {e}"),
        }
    }
}

impl std::error::Error for LocaleError {}

/// A registered locale.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Locale {
    pub id: String,
    pub name: String,
    /// POSIX locale code, e.g. `en_US.UTF-8`.
    pub code: String,
}

/// Validate a POSIX locale code: `language[_territory][.codeset][@modifier]`.
/// Language is 2-3 alpha chars; territory 2 alpha or 3 digits;
/// codeset alnum/_/+/-; modifier similar.
pub fn valid_locale_code(code: &str) -> bool {
    if code.is_empty() || code.len() > 128 {
        return false;
    }
    // POSIX special locales.
    if code == "C" || code == "POSIX" {
        return true;
    }
    // Split off modifier.
    let (base, _) = match code.split_once('@') {
        Some((b, m)) => {
            if m.is_empty()
                || m.contains('@')
                || !m.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            {
                return false;
            }
            (b, m)
        }
        None => (code, ""),
    };
    let _ = base;
    // Split off codeset.
    let lang_terr = match base.split_once('.') {
        Some((lt, cs)) => {
            if cs.is_empty()
                || !cs
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '+')
            {
                return false;
            }
            lt
        }
        None => base,
    };
    // Language[_script][_territory]: script is 4 alpha, territory is
    // 2 alpha or 3 digits.
    let parts: Vec<&str> = lang_terr.split('_').collect();
    if parts.is_empty() || parts.len() > 3 {
        return false;
    }
    let lang = parts[0];
    if lang.len() < 2 || lang.len() > 3 || !lang.chars().all(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    match parts.len() {
        1 => true,
        2 => {
            let t = parts[1];
            (t.len() == 2 && t.chars().all(|c| c.is_ascii_alphabetic()))
                || (t.len() == 3 && t.chars().all(|c| c.is_ascii_digit()))
                || (t.len() == 4 && t.chars().all(|c| c.is_ascii_alphabetic()))
        }
        3 => {
            let script = parts[1];
            let terr = parts[2];
            script.len() == 4
                && script.chars().all(|c| c.is_ascii_alphabetic())
                && ((terr.len() == 2 && terr.chars().all(|c| c.is_ascii_alphabetic()))
                    || (terr.len() == 3 && terr.chars().all(|c| c.is_ascii_digit())))
        }
        _ => false,
    }
}

impl Locale {
    /// Build a fallback chain for this locale's code, most-specific first.
    ///
    /// `zh_Hant_TW.UTF-8@x` style inputs degrade progressively:
    /// full code → without modifier → without codeset → territory
    /// dropped → language-only → `C`.
    pub fn fallback_chain(code: &str) -> Vec<String> {
        let mut chain = Vec::new();
        let mut push = |s: String| {
            if !chain.contains(&s) {
                chain.push(s);
            }
        };
        push(code.to_string());
        if let Some((base, _)) = code.split_once('@') {
            push(base.to_string());
        }
        let base = code.split('@').next().unwrap_or(code);
        let (lt, cs) = match base.split_once('.') {
            Some((l, c)) => (l.to_string(), Some(c.to_string())),
            None => (base.to_string(), None),
        };
        // Name variants: zh_Hant_TW → zh_Hant → zh.
        let mut variants = vec![lt.clone()];
        let mut cur = lt.as_str();
        while let Some((parent, _)) = cur.rsplit_once('_') {
            if parent.is_empty() {
                break;
            }
            variants.push(parent.to_string());
            cur = parent;
        }
        // For each variant prefer the requested codeset, then the bare name.
        for v in &variants {
            if let Some(c) = &cs {
                push(format!("{v}.{c}"));
            }
            push(v.clone());
        }
        push("C".to_string());
        chain
    }
}

/// Locale registry and current-locale state.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LocaleConfig {
    pub current: String,
    pub locales: BTreeMap<String, Locale>,
}

impl LocaleConfig {
    /// New config defaulting to `en_US.UTF-8` with no registered locales.
    pub fn new() -> Self {
        Self {
            current: "en_US.UTF-8".to_string(),
            locales: BTreeMap::new(),
        }
    }

    /// Register a locale after validating fields and code.
    pub fn add_locale(&mut self, locale: Locale) -> Result<(), LocaleError> {
        if locale.name.is_empty() || locale.code.is_empty() {
            return Err(LocaleError::EmptyField);
        }
        if !valid_locale_code(&locale.code) {
            return Err(LocaleError::InvalidLocale(locale.code));
        }
        self.locales.insert(locale.id.clone(), locale);
        Ok(())
    }

    /// Set the current locale; it must be a registered locale code.
    pub fn set_current(&mut self, code: &str) -> Result<(), LocaleError> {
        if !valid_locale_code(code) {
            return Err(LocaleError::InvalidLocale(code.to_string()));
        }
        if !self.locales.values().any(|l| l.code == code) {
            return Err(LocaleError::UnknownLocale(code.to_string()));
        }
        self.current = code.to_string();
        Ok(())
    }

    /// All registered locales in deterministic (id) order.
    pub fn list_locales(&self) -> Vec<&Locale> {
        self.locales.values().collect()
    }

    /// Find the best registered locale for `requested` by walking its
    /// fallback chain. Returns the matching locale's code.
    pub fn resolve(&self, requested: &str) -> Option<String> {
        for candidate in Locale::fallback_chain(requested) {
            if let Some(l) = self.locales.values().find(|l| l.code == candidate) {
                return Some(l.code.clone());
            }
        }
        None
    }

    /// Negotiate among `candidates` (preference order) and return the
    /// first registered locale that satisfies any candidate's chain.
    pub fn negotiate(&self, candidates: &[String]) -> Option<String> {
        for c in candidates {
            if let Some(code) = self.resolve(c) {
                return Some(code);
            }
        }
        None
    }

    /// Fallback chain for the current locale.
    pub fn current_chain(&self) -> Vec<String> {
        Locale::fallback_chain(&self.current)
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn locale(id: &str, code: &str) -> Locale {
        Locale {
            id: id.to_string(),
            name: format!("Locale {id}"),
            code: code.to_string(),
        }
    }

    #[test]
    fn locale_code_validation() {
        // Arrange & Act & Assert
        assert!(valid_locale_code("en_US.UTF-8"));
        assert!(valid_locale_code("C"));
        assert!(valid_locale_code("zh_Hant_TW"));
        assert!(valid_locale_code("sr_RS@latin"));
        assert!(!valid_locale_code(""));
        assert!(!valid_locale_code("en__US"));
        assert!(!valid_locale_code("e"));
        assert!(!valid_locale_code("en_US.UTF-8@a@b"));
        assert!(!valid_locale_code("123_US"));
    }

    #[test]
    fn fallback_chain_degrades() {
        // Arrange
        let chain = Locale::fallback_chain("zh_Hant_TW.UTF-8@foo");
        // Act & Assert
        assert_eq!(chain[0], "zh_Hant_TW.UTF-8@foo");
        assert!(chain.contains(&"zh_Hant_TW.UTF-8".to_string()));
        assert!(chain.contains(&"zh_Hant_TW".to_string()));
        assert!(chain.contains(&"zh_Hant".to_string()) || chain.contains(&"zh".to_string()));
        assert_eq!(chain.last().unwrap(), "C");
    }

    #[test]
    fn add_locale_validates() {
        // Arrange
        let mut cfg = LocaleConfig::new();
        // Act & Assert
        assert!(cfg.add_locale(locale("1", "en_US.UTF-8")).is_ok());
        assert!(matches!(
            cfg.add_locale(Locale {
                id: "2".into(),
                name: String::new(),
                code: "fr_FR.UTF-8".into()
            }),
            Err(LocaleError::EmptyField)
        ));
        assert!(matches!(
            cfg.add_locale(locale("3", "not a locale!!")),
            Err(LocaleError::InvalidLocale(_))
        ));
    }

    #[test]
    fn set_current_requires_registered_locale() {
        // Arrange
        let mut cfg = LocaleConfig::new();
        cfg.add_locale(locale("1", "en_US.UTF-8")).unwrap();
        cfg.add_locale(locale("2", "de_DE.UTF-8")).unwrap();
        // Act & Assert
        assert!(cfg.set_current("de_DE.UTF-8").is_ok());
        assert_eq!(cfg.current, "de_DE.UTF-8");
        assert!(matches!(
            cfg.set_current("fr_FR.UTF-8"),
            Err(LocaleError::UnknownLocale(_))
        ));
        assert!(matches!(
            cfg.set_current("bad locale"),
            Err(LocaleError::InvalidLocale(_))
        ));
    }

    #[test]
    fn resolve_walks_fallback_chain() {
        // Arrange
        let mut cfg = LocaleConfig::new();
        cfg.add_locale(locale("1", "en_US.UTF-8")).unwrap();
        cfg.add_locale(locale("2", "zh.UTF-8")).unwrap();
        // Act & Assert: zh_Hant_TW degrades to zh
        assert_eq!(cfg.resolve("zh_Hant_TW.UTF-8").as_deref(), Some("zh.UTF-8"));
        // Exact match wins
        assert_eq!(cfg.resolve("en_US.UTF-8").as_deref(), Some("en_US.UTF-8"));
        // Unknown language → None
        assert_eq!(cfg.resolve("xx_YY.UTF-8"), None);
    }

    #[test]
    fn negotiate_picks_first_satisfiable_candidate() {
        // Arrange
        let mut cfg = LocaleConfig::new();
        cfg.add_locale(locale("1", "en_US.UTF-8")).unwrap();
        cfg.add_locale(locale("2", "de_DE.UTF-8")).unwrap();
        let candidates = vec!["fr_FR.UTF-8".to_string(), "de_DE.UTF-8".to_string()];
        // Act & Assert
        assert_eq!(cfg.negotiate(&candidates).as_deref(), Some("de_DE.UTF-8"));
        assert_eq!(cfg.negotiate(&[]), None);
    }

    #[test]
    fn json_roundtrip() {
        // Arrange
        let mut cfg = LocaleConfig::new();
        cfg.add_locale(locale("1", "en_US.UTF-8")).unwrap();
        cfg.set_current("en_US.UTF-8").unwrap();
        // Act
        let json = cfg.to_json().unwrap();
        let back = LocaleConfig::from_json(&json).unwrap();
        // Assert
        assert_eq!(back.current, "en_US.UTF-8");
        assert_eq!(back.list_locales().len(), 1);
    }
}
