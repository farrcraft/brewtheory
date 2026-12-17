//! The mock command client answers from fixtures (`src/commands/fixtures/`), so the browser dev loop and the E2E tests
//! never compute anything in TypeScript (PLAN-0002 PC-4). This test runs every fixture through the real command and
//! requires the same answer, so a mock can't drift from Rust.

use std::fs;
use std::path::Path;

use brewtheory_lib::{GravityUnitDto, QuantityDto, convert_gravity};
use serde::Deserialize;
use serde_json::Value;

const CONVERT_GRAVITY_FIXTURES: &str = "../src/commands/fixtures/convert-gravity.json";

/// One fixture: the arguments, and either the `ok` result or the `error` the command returns.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fixture {
    name: String,
    input: QuantityDto,
    to: GravityUnitDto,
    #[serde(default)]
    ok: Option<Value>,
    #[serde(default)]
    error: Option<Value>,
}

#[test]
fn convert_gravity_fixtures_match_the_command() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(CONVERT_GRAVITY_FIXTURES);
    let text = fs::read_to_string(&path).expect("read the fixtures");
    let fixtures: Vec<Fixture> = serde_json::from_str(&text).expect("parse the fixtures");
    assert!(!fixtures.is_empty(), "{} has no fixtures", path.display());

    for fixture in fixtures {
        let actual = match convert_gravity(fixture.input, fixture.to) {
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
