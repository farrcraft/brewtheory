//! The preferences commands' fixtures. The mock is stateful, so each one also has the document before and after the call.

use std::collections::BTreeMap;
use std::fs;

use brewtheory_lib::boundary::ErrorDto;
use brewtheory_lib::preferences::{self, LocaleDto, PreferencesDto, PreferencesStore};
use brewtheory_lib::session::Session;
use bt_units::{QuantityKind, Unit, UnitPreferences, UnitSystem};
use serde::{Deserialize, Serialize};
use tempfile::TempDir;

use super::{Answer, FixtureFile};

/// The stored document. It has a type here so that its fields keep their order in the files.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Document {
    version: u32,
    system: String,
    overrides: BTreeMap<String, String>,
}

/// A recorded answer of a preferences command.
#[derive(Serialize)]
struct Fixture<Args> {
    name: &'static str,
    /// The stored document before the call, or `null` on a first launch.
    before: Option<Document>,
    args: Args,
    /// The document in effect once the call has succeeded.
    #[serde(skip_serializing_if = "Option::is_none")]
    after: Option<Document>,
    #[serde(flatten)]
    answer: Answer<PreferencesDto>,
}

/// A session, and a store in a temporary directory.
pub(super) struct Bench {
    directory: TempDir,
    store: PreferencesStore,
    pub session: Session,
}

impl Bench {
    fn new(stored: Option<&UnitPreferences>) -> Self {
        let directory = tempfile::tempdir().expect("creates a directory");
        let bench = Self {
            store: PreferencesStore::new(directory.path().to_owned()),
            directory,
            session: Session::default(),
        };
        if let Some(preferences) = stored {
            bench.save(preferences);
        }
        bench
    }

    /// A session as the app has it after it started with `stored` in this locale.
    pub fn started(stored: &UnitPreferences, decimal_separator: &str, language: &str) -> Self {
        let bench = Self::new(Some(stored));
        let locale = LocaleDto {
            decimal_separator: decimal_separator.to_owned(),
            language: language.to_owned(),
        };
        preferences::load_preferences(&bench.session, &bench.store, &locale);
        bench
    }

    fn save(&self, preferences: &UnitPreferences) {
        self.store.save(preferences).expect("saves");
    }

    /// The stored document.
    pub fn document(&self) -> Option<Document> {
        let json = fs::read(self.directory.path().join("preferences.json")).ok()?;
        Some(serde_json::from_slice(&json).expect("is the document"))
    }
}

/// Runs `load_preferences` as the app does when it starts with `stored`.
fn load(
    name: &'static str,
    stored: Option<&UnitPreferences>,
    decimal_separator: &str,
    language: &str,
) -> Fixture<impl Serialize + use<>> {
    #[derive(Serialize)]
    struct Args {
        locale: Locale,
    }
    /// `LocaleDto` only deserializes.
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Locale {
        decimal_separator: String,
        language: String,
    }
    let locale = LocaleDto {
        decimal_separator: decimal_separator.to_owned(),
        language: language.to_owned(),
    };
    let bench = Bench::new(stored);
    let before = bench.document();
    let loaded = preferences::load_preferences(&bench.session, &bench.store, &locale);
    // Loading stores nothing, so what is in effect has to be saved to see its document.
    let in_effect = bench.session.lock().preferences.clone();
    bench.save(&in_effect.expect("are loaded"));
    Fixture {
        name,
        before,
        args: Args {
            locale: Locale {
                decimal_separator: locale.decimal_separator,
                language: locale.language,
            },
        },
        after: bench.document(),
        answer: Answer::Ok(loaded),
    }
}

/// Runs a command that changes the preferences, in a session that has loaded `stored`.
fn change<Args: Serialize>(
    name: &'static str,
    stored: &UnitPreferences,
    args: Args,
    command: impl Fn(&Session, &PreferencesStore, &Args) -> Result<PreferencesDto, ErrorDto>,
) -> Fixture<Args> {
    let bench = Bench::started(stored, ".", "en-US");
    let before = bench.document();
    let result = command(&bench.session, &bench.store, &args);
    Fixture {
        name,
        before,
        args,
        after: if result.is_ok() {
            bench.document()
        } else {
            None
        },
        answer: result.into(),
    }
}

pub(super) fn with_plato(system: UnitSystem) -> UnitPreferences {
    let mut preferences = UnitPreferences::new(system);
    preferences
        .set_override(QuantityKind::Gravity, Unit::Plato)
        .expect("gravity can be in °P");
    preferences
}

pub fn files() -> Vec<FixtureFile> {
    vec![
        load_preferences(),
        set_unit_system(),
        set_unit_override(),
        clear_unit_override(),
        reset_unit_overrides(),
    ]
}

fn load_preferences() -> FixtureFile {
    let us = UnitPreferences::new(UnitSystem::Us);
    let us_plato = with_plato(UnitSystem::Us);
    let metric_plato = with_plato(UnitSystem::Metric);
    let fixtures = [
        load("first launch in the US", None, ".", "en-US"),
        load("first launch in Germany", None, ",", "de-DE"),
        load("stored system", Some(&us), ".", "en-US"),
        load("stored system and override", Some(&us_plato), ".", "en-US"),
        load(
            "stored metric and override",
            Some(&metric_plato),
            ".",
            "en-US",
        ),
    ];
    FixtureFile::new(
        "commands/preferences/fixtures/load-preferences.json",
        &fixtures,
    )
}

fn set_unit_system() -> FixtureFile {
    #[derive(Serialize)]
    struct Args {
        system: &'static str,
    }
    let set = |name, stored: &UnitPreferences, system| {
        change(name, stored, Args { system }, |session, store, args| {
            preferences::set_unit_system(session, store, args.system)
        })
    };
    let us_plato = with_plato(UnitSystem::Us);
    let metric_plato = with_plato(UnitSystem::Metric);
    let us = UnitPreferences::new(UnitSystem::Us);
    let fixtures = [
        set("US to metric keeps the override", &us_plato, "metric"),
        set("metric to US keeps the override", &metric_plato, "us"),
        set("unknown system", &us, "imperial"),
    ];
    FixtureFile::new(
        "commands/preferences/fixtures/set-unit-system.json",
        &fixtures,
    )
}

fn set_unit_override() -> FixtureFile {
    #[derive(Serialize)]
    struct Args {
        kind: &'static str,
        unit: &'static str,
    }
    let us = UnitPreferences::new(UnitSystem::Us);
    let set = |name, kind, unit| {
        change(name, &us, Args { kind, unit }, |session, store, args| {
            preferences::set_unit_override(session, store, args.kind, args.unit)
        })
    };
    let fixtures = [
        set("gravity in °P", "gravity", "plato"),
        set("a unit of another kind", "gravity", "SRM"),
    ];
    FixtureFile::new(
        "commands/preferences/fixtures/set-unit-override.json",
        &fixtures,
    )
}

fn clear_unit_override() -> FixtureFile {
    #[derive(Serialize)]
    struct Args {
        kind: &'static str,
    }
    let fixture = change(
        "back to the default",
        &with_plato(UnitSystem::Us),
        Args { kind: "gravity" },
        |session, store, args| preferences::clear_unit_override(session, store, args.kind),
    );
    FixtureFile::new(
        "commands/preferences/fixtures/clear-unit-override.json",
        &[fixture],
    )
}

fn reset_unit_overrides() -> FixtureFile {
    #[derive(Serialize)]
    struct Args {}
    let fixture = change(
        "with an override",
        &with_plato(UnitSystem::Us),
        Args {},
        |session, store, Args {}| preferences::reset_unit_overrides(session, store),
    );
    FixtureFile::new(
        "commands/preferences/fixtures/reset-unit-overrides.json",
        &[fixture],
    )
}
