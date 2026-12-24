//! The mock command client answers from fixtures (`src/commands/<feature>/fixtures/`), so the browser dev loop and the E2E tests
//! never compute anything in TypeScript (PLAN-0002 PC-4). These tests run every fixture through the real service and
//! require the same answer, so a mock can't drift from Rust.

#![allow(clippy::too_many_lines)] // ADR-0008 exempts tests from the limit.

use std::fs;
use std::path::Path;

use brewtheory_lib::boundary::{ErrorDto, QuantityDto};
use brewtheory_lib::preferences::{self, LocaleDto, PreferencesDto, PreferencesStore};
use brewtheory_lib::session::Session;
use brewtheory_lib::units;
use bt_units::NumberFormat;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

const COMMANDS: &str = "../src/commands";

/// One fixture: the locale, the arguments, and either the `ok` result or the `error` the command returns.
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Fixture<Args> {
    name: String,
    decimal_separator: String,
    args: Args,
    #[serde(default, deserialize_with = "present")]
    ok: Option<Value>,
    #[serde(default, deserialize_with = "present")]
    error: Option<Value>,
}

/// Keeps a `null` answer (`conversion_info` for an exact conversion) distinct from a missing one.
fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Value>, D::Error> {
    Value::deserialize(deserializer).map(Some)
}

fn check<Args: DeserializeOwned, T: Serialize>(
    file: &str,
    command: impl Fn(NumberFormat, Args) -> Result<T, ErrorDto>,
) {
    for fixture in read::<Fixture<Args>>(file) {
        let number_format = NumberFormat::from_decimal_separator(&fixture.decimal_separator);
        let actual = command(number_format, fixture.args);
        assert_answer(file, &fixture.name, actual, fixture.ok, fixture.error);
    }
}

/// The fixtures in `file`, of which there must be some.
fn read<F: DeserializeOwned>(file: &str) -> Vec<F> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(COMMANDS)
        .join(file);
    let text = fs::read_to_string(&path).expect("read the fixtures");
    let fixtures: Vec<F> = serde_json::from_str(&text).expect("parse the fixtures");
    assert!(!fixtures.is_empty(), "{file} has no fixtures");
    fixtures
}

/// Requires the command's answer to be the fixture's `ok` or `error`.
fn assert_answer<T: Serialize>(
    file: &str,
    name: &str,
    actual: Result<T, ErrorDto>,
    ok: Option<Value>,
    error: Option<Value>,
) {
    let actual = match actual {
        Ok(result) => ("ok", serde_json::to_value(result).expect("serialize")),
        Err(error) => ("error", serde_json::to_value(error).expect("serialize")),
    };
    let expected = match (ok, error) {
        (Some(ok), None) => ("ok", ok),
        (None, Some(error)) => ("error", error),
        _ => panic!("fixture `{name}` needs exactly one of `ok` and `error`"),
    };
    assert!(
        actual == expected,
        "fixture `{name}` in {file} doesn't match the command.\n  fixture: {} {}\n  command: {} {}",
        expected.0,
        expected.1,
        actual.0,
        actual.1,
    );
}

#[test]
fn parse_quantity_fixtures_match_the_command() {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Args {
        text: String,
        kind: String,
        unit: String,
    }
    check(
        "units/fixtures/parse-quantity.json",
        |number_format, args: Args| {
            units::parse_quantity(number_format, &args.text, &args.kind, &args.unit)
        },
    );
}

#[test]
fn convert_quantity_fixtures_match_the_command() {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Args {
        value: QuantityDto,
        kind: String,
        to: String,
    }
    check(
        "units/fixtures/convert-quantity.json",
        |number_format, args: Args| {
            units::convert_quantity(number_format, &args.value, &args.kind, &args.to)
        },
    );
}

#[test]
fn conversion_info_fixtures_match_the_command() {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Args {
        kind: String,
        from: String,
        to: String,
    }
    check(
        "units/fixtures/conversion-info.json",
        |number_format, args: Args| {
            units::conversion_info(number_format, &args.kind, &args.from, &args.to)
        },
    );
}

/// A fixture of a preferences command. The mock is stateful, so a fixture also has the stored document `before` the call
/// (`null` for none) and the document in effect `after` a call that succeeds.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PreferencesFixture<Args> {
    name: String,
    before: Option<Value>,
    args: Args,
    after: Option<Value>,
    ok: Option<Value>,
    error: Option<Value>,
}

fn en_us() -> LocaleDto {
    LocaleDto {
        decimal_separator: ".".into(),
        language: "en-US".into(),
    }
}

/// Runs every fixture in `file` on a store that holds its `before`. The session is loaded first, unless the command
/// `loads` it. A command that loads must leave the store alone; any other must store `after`.
fn check_preferences<Args: DeserializeOwned>(
    file: &str,
    loads: bool,
    command: impl Fn(&Session, &PreferencesStore, Args) -> Result<PreferencesDto, ErrorDto>,
) {
    for fixture in read::<PreferencesFixture<Args>>(file) {
        let name = &fixture.name;
        let directory = tempfile::tempdir().expect("create a directory");
        let path = directory.path().join("preferences.json");
        let stored = || -> Option<Value> {
            let json = fs::read(&path).ok()?;
            Some(serde_json::from_slice(&json).expect("parse the stored document"))
        };
        if let Some(before) = &fixture.before {
            fs::write(&path, before.to_string()).expect("write the document");
        }
        let store = PreferencesStore::new(directory.path().to_owned());
        let session = Session::default();
        if !loads {
            assert!(
                store.load().is_some(),
                "`{name}` starts from a bad document"
            );
            preferences::load_preferences(&session, &store, &en_us());
        }

        let actual = command(&session, &store, fixture.args);
        assert_eq!(actual.is_ok(), fixture.after.is_some(), "`{name}`: `after`");
        if loads || actual.is_err() {
            assert_eq!(stored(), fixture.before, "`{name}` changed the store");
        } else {
            assert_eq!(stored(), fixture.after, "`{name}`: the stored document");
        }
        if let (Ok(actual), Some(after)) = (&actual, &fixture.after) {
            // The document in effect isn't stored by a load, so check that it gives the same preferences.
            fs::write(&path, after.to_string()).expect("write the document");
            assert!(
                store.load().is_some(),
                "`{name}`: `after` is a bad document"
            );
            let reloaded = preferences::load_preferences(&Session::default(), &store, &en_us());
            assert_eq!(actual, &reloaded, "`{name}`: `after`");
        }
        assert_answer(file, name, actual, fixture.ok, fixture.error);
    }
}

#[test]
fn load_preferences_fixtures_match_the_command() {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Args {
        locale: LocaleDto,
    }
    check_preferences(
        "preferences/fixtures/load-preferences.json",
        true,
        |session, store, args: Args| {
            Ok(preferences::load_preferences(session, store, &args.locale))
        },
    );
}

#[test]
fn set_unit_system_fixtures_match_the_command() {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Args {
        system: String,
    }
    check_preferences(
        "preferences/fixtures/set-unit-system.json",
        false,
        |session, store, args: Args| preferences::set_unit_system(session, store, &args.system),
    );
}

#[test]
fn set_unit_override_fixtures_match_the_command() {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Args {
        kind: String,
        unit: String,
    }
    check_preferences(
        "preferences/fixtures/set-unit-override.json",
        false,
        |session, store, args: Args| {
            preferences::set_unit_override(session, store, &args.kind, &args.unit)
        },
    );
}

#[test]
fn clear_unit_override_fixtures_match_the_command() {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Args {
        kind: String,
    }
    check_preferences(
        "preferences/fixtures/clear-unit-override.json",
        false,
        |session, store, args: Args| preferences::clear_unit_override(session, store, &args.kind),
    );
}

#[test]
fn reset_unit_overrides_fixtures_match_the_command() {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Args {}
    check_preferences(
        "preferences/fixtures/reset-unit-overrides.json",
        false,
        |session, store, Args {}| preferences::reset_unit_overrides(session, store),
    );
}
