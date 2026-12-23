//! The mock command client answers from fixtures (`src/commands/<feature>/fixtures/`), so the browser dev loop and the E2E tests
//! never compute anything in TypeScript (PLAN-0002 PC-4). These tests run every fixture through the real service and
//! require the same answer, so a mock can't drift from Rust.

#![allow(clippy::too_many_lines)] // ADR-0008 exempts tests from the limit.

use std::fs;
use std::path::Path;

use brewtheory_lib::boundary::{ErrorDto, QuantityDto};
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
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(COMMANDS)
        .join(file);
    let text = fs::read_to_string(&path).expect("read the fixtures");
    let fixtures: Vec<Fixture<Args>> = serde_json::from_str(&text).expect("parse the fixtures");
    assert!(!fixtures.is_empty(), "{} has no fixtures", path.display());

    for fixture in fixtures {
        let number_format = NumberFormat::from_decimal_separator(&fixture.decimal_separator);
        let actual = match command(number_format, fixture.args) {
            Ok(result) => ("ok", serde_json::to_value(result).expect("serialize")),
            Err(error) => ("error", serde_json::to_value(error).expect("serialize")),
        };
        let expected = match (fixture.ok, fixture.error) {
            (Some(ok), None) => ("ok", ok),
            (None, Some(error)) => ("error", error),
            _ => panic!(
                "fixture `{}` needs exactly one of `ok` and `error`",
                fixture.name
            ),
        };
        assert!(
            actual == expected,
            "fixture `{}` in {} doesn't match the command.\n  fixture: {} {}\n  command: {} {}",
            fixture.name,
            path.display(),
            expected.0,
            expected.1,
            actual.0,
            actual.1,
        );
    }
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
