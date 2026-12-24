//! The device's locale, as the UI reads it from the platform.

use bt_units::NumberFormat;
use serde::Deserialize;
use specta::Type;

/// The device's locale. The UI passes what the platform reports, unprocessed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct LocaleDto {
    /// The symbol before the decimals, from `Intl.NumberFormat`. Anything but "," counts as ".".
    pub decimal_separator: String,
    /// The language tag (BCP 47), from `navigator.language`, such as `"en-US"`.
    pub language: String,
}

impl LocaleDto {
    /// How the locale writes numbers.
    pub(super) fn number_format(&self) -> NumberFormat {
        NumberFormat::from_decimal_separator(&self.decimal_separator)
    }

    /// The two-letter region in the language tag, if it has one. Regions come after the language and an optional
    /// script (`zh-Hant-TW`), and before any extension, which starts with a single character (`en-u-hc-h12`).
    pub(super) fn region(&self) -> Option<&str> {
        self.language
            .split('-')
            .skip(1)
            .take_while(|subtag| subtag.len() > 1)
            .find(|subtag| subtag.len() == 2 && subtag.bytes().all(|b| b.is_ascii_alphabetic()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_region_is_read_from_the_language_tag() {
        for (language, region) in [
            ("en-US", Some("US")),
            ("de-DE", Some("DE")),
            ("en-us", Some("us")),
            ("zh-Hant-TW", Some("TW")),
            ("en-US-u-hc-h12", Some("US")),
            ("en", None),
            ("", None),
            ("us", None),
            ("es-419", None),
            ("sr-Latn", None),
            ("en-u-hc-h12", None),
            ("en-x-us", None),
        ] {
            let locale = LocaleDto {
                decimal_separator: ".".into(),
                language: language.into(),
            };
            assert_eq!(locale.region(), region, "{language}");
        }
    }
}
