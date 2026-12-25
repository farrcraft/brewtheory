//! The calculators commands' fixtures, on the reference calculators. An answer depends on the locale and on the
//! preferences in effect, so each one also has those.

use std::collections::BTreeSet;

use brewtheory_lib::calculators::{self, EvaluationDto, FormDto};
use brewtheory_lib::registry;
use bt_units::{UnitPreferences, UnitSystem};
use serde::Serialize;
use serde_json::{Value, json};

use super::preferences::{Bench, Document, with_plato};
use super::{Answer, FixtureFile};

pub fn files() -> Vec<FixtureFile> {
    vec![list_calculators(), evaluate_calculator()]
}

fn list_calculators() -> FixtureFile {
    #[derive(Serialize)]
    struct Fixture<T> {
        name: &'static str,
        #[serde(flatten)]
        answer: Answer<T>,
    }
    let fixture = Fixture {
        name: "a debug build",
        answer: Answer::Ok(calculators::list_calculators(&registry())),
    };
    FixtureFile::new("calculators/fixtures/list-calculators.json", &[fixture])
}

/// A recorded answer of `evaluate_calculator`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Fixture {
    name: String,
    decimal_separator: &'static str,
    /// The preferences in effect.
    preferences: Option<Document>,
    args: Args,
    #[serde(flatten)]
    answer: Answer<EvaluationDto>,
}

#[derive(Serialize)]
struct Args {
    calculator: &'static str,
    /// As the UI sends it, so this also tests that Rust can read it.
    form: Value,
}

/// A brewer's device, and what was evaluated on it.
struct Recorder {
    device: &'static str,
    decimal_separator: &'static str,
    bench: Bench,
    fixtures: Vec<Fixture>,
}

impl Recorder {
    fn new(
        device: &'static str,
        preferences: &UnitPreferences,
        decimal_separator: &'static str,
        language: &str,
    ) -> Self {
        Self {
            device,
            decimal_separator,
            bench: Bench::started(preferences, decimal_separator, language),
            fixtures: Vec::new(),
        }
    }

    /// Evaluates a form with these `inputs` and `outputs`.
    fn record(&mut self, name: &str, calculator: &'static str, inputs: Value, outputs: Value) {
        let form = json!({ "inputs": inputs, "outputs": outputs });
        let request: FormDto = serde_json::from_value(form.clone()).expect("is a form");
        let session = &self.bench.session;
        let result = calculators::evaluate_calculator(&registry(), session, calculator, &request);
        self.fixtures.push(Fixture {
            name: format!("{}: {name}", self.device),
            decimal_separator: self.decimal_separator,
            preferences: self.bench.document(),
            args: Args { calculator, form },
            answer: result.into(),
        });
    }

    /// Types each of `texts` into the gravity field, one character at a time.
    fn type_gravity(&mut self, calculator: &'static str, texts: &[&str]) {
        let mut typed = BTreeSet::new();
        for text in texts {
            for end in 1..=text.len() {
                let text = &text[..end];
                if typed.insert(text) {
                    let name = format!("{calculator}, gravity \"{text}\"");
                    self.record(&name, calculator, gravity(text), json!({}));
                }
            }
        }
    }
}

fn gravity(text: &str) -> Value {
    json!({ "gravity": { "entry": { "typed": text } } })
}

const A: &str = "reference_a";
const B: &str = "reference_b";

fn evaluate_calculator() -> FixtureFile {
    let fixtures: Vec<Fixture> = [us(), us_with_plato(), metric(), german()]
        .into_iter()
        .flat_map(|recorder| recorder.fixtures)
        .collect();
    FixtureFile::new("calculators/fixtures/evaluate-calculator.json", &fixtures)
}

fn us() -> Recorder {
    let preferences = UnitPreferences::new(UnitSystem::Us);
    let mut us = Recorder::new("US", &preferences, ".", "en-US");
    us.record("untouched", A, json!({}), json!({}));
    us.record("untouched", B, json!({}), json!({}));
    // A result, a warning, and an error, with everything on the way to them.
    us.type_gravity(A, &["1.050", "1.140", "1.350"]);
    us.type_gravity(B, &["1.050", "1.140"]);
    us.record("not a number", A, gravity("abc"), json!({}));
    us.record(
        "one result is blocked",
        A,
        json!({ "volume": { "entry": { "typed": "-1" } }, "gravity": { "entry": { "typed": "1.050" } } }),
        json!({}),
    );
    us.record(
        "result in °C",
        A,
        gravity("1.050"),
        json!({ "temperature": { "unit": "C" } }),
    );
    for text in ["1.050", "1.140"] {
        us.record(
            &format!("other model, gravity \"{text}\""),
            A,
            gravity(text),
            json!({ "temperature": { "model": "gentle" } }),
        );
    }
    us.record(
        "fields switched to other units",
        A,
        json!({
            "volume": { "entry": { "held": { "value": 20, "unit": "l" } }, "unit": "l" },
            "gravity": { "entry": { "held": { "value": 1.14, "unit": "sg" } }, "unit": "plato" },
        }),
        json!({}),
    );
    us.record("unknown calculator", "mystery", json!({}), json!({}));
    us.record(
        "unknown unit",
        A,
        json!({ "gravity": { "entry": { "typed": "1.050" }, "unit": "xyz" } }),
        json!({}),
    );
    us
}

fn us_with_plato() -> Recorder {
    let preferences = with_plato(UnitSystem::Us);
    let mut us = Recorder::new("US with °P", &preferences, ".", "en-US");
    us.record("untouched", A, json!({}), json!({}));
    us.record("held gravity", A, held_gravity(), json!({}));
    us
}

fn metric() -> Recorder {
    let preferences = UnitPreferences::new(UnitSystem::Metric);
    let mut metric = Recorder::new("Metric", &preferences, ".", "en-US");
    metric.record("untouched", A, json!({}), json!({}));
    metric.record("held gravity", A, held_gravity(), json!({}));
    metric
}

fn german() -> Recorder {
    let preferences = UnitPreferences::new(UnitSystem::Metric);
    let mut german = Recorder::new("Germany", &preferences, ",", "de-DE");
    german.record("untouched", A, json!({}), json!({}));
    german.type_gravity(A, &["1,050"]);
    german
}

/// The same quantity on every device, which each one shows in its own unit.
fn held_gravity() -> Value {
    json!({ "gravity": { "entry": { "held": { "value": 1.05, "unit": "sg" } } } })
}
