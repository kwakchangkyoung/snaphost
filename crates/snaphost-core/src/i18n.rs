//! Minimal Korean / English localization for backend-produced text
//! (error messages, validation reasons, sample profiles, tray menu).

use serde::{Deserialize, Serialize};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

static ENGLISH: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Locale {
    Ko,
    En,
}

/// User preference stored in settings: `"system"`, `"ko"` or `"en"`.
pub const LANGUAGE_SYSTEM: &str = "system";

pub fn set_locale(locale: Locale) {
    ENGLISH.store(locale == Locale::En, Ordering::SeqCst);
}

pub fn locale() -> Locale {
    if is_en() { Locale::En } else { Locale::Ko }
}

pub fn is_en() -> bool {
    ENGLISH.load(Ordering::SeqCst)
}

/// Korean if the first macOS preferred language is Korean, English otherwise.
pub fn system_locale() -> Locale {
    let langs = Command::new("defaults")
        .args(["read", "-g", "AppleLanguages"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    locale_from_apple_languages(&langs)
}

fn locale_from_apple_languages(raw: &str) -> Locale {
    // Output looks like: (\n    "ko-KR",\n    "en-KR"\n)
    let first = raw
        .split('"')
        .nth(1)
        .or_else(|| raw.trim_start_matches(['(', ' ', '\n']).split([',', '\n']).next())
        .unwrap_or("")
        .trim();
    if first.to_lowercase().starts_with("ko") {
        Locale::Ko
    } else {
        Locale::En
    }
}

/// Resolve a stored language preference to the locale to use.
pub fn resolve(preference: &str) -> Locale {
    match preference {
        "ko" => Locale::Ko,
        "en" => Locale::En,
        _ => system_locale(),
    }
}

/// `tr!("한국어 {x}", "English {x}")` formats the string for the current locale.
#[macro_export]
macro_rules! tr {
    ($ko:literal, $en:literal $(,)?) => {
        if $crate::i18n::is_en() {
            format!($en)
        } else {
            format!($ko)
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_apple_languages() {
        assert_eq!(locale_from_apple_languages("(\n    \"ko-KR\",\n    \"en-KR\"\n)\n"), Locale::Ko);
        assert_eq!(locale_from_apple_languages("(\n    \"en-US\",\n    \"ko-KR\"\n)\n"), Locale::En);
        assert_eq!(locale_from_apple_languages("(\n    ko,\n    en\n)\n"), Locale::Ko);
        assert_eq!(locale_from_apple_languages(""), Locale::En);
    }

    #[test]
    fn tr_formats_with_captured_args() {
        let port = 80;
        set_locale(Locale::En);
        assert_eq!(crate::tr!("포트 {port}", "port {port}"), "port 80");
        set_locale(Locale::Ko);
        assert_eq!(crate::tr!("포트 {port}", "port {port}"), "포트 80");
    }
}
