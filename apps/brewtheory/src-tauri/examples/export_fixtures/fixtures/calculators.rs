//! The calculators commands' fixtures, on the reference calculators. An answer depends on the locale, the preferences in
//! effect, and the brewer's default models, so each one also has those.
//!
//! The commands that load and save have no fixtures, because their answers are only what was saved before.

use std::collections::{BTreeMap, BTreeSet};

use brewtheory_lib::calculators::{self, CalculatorsStore, EvaluationDto, FormDto};
use brewtheory_lib::registry;
use bt_units::{QuantityKind, Unit, UnitPreferences, UnitSystem};
use serde::Serialize;
use serde_json::{Value, json};
use tempfile::TempDir;

use super::preferences::{Bench, Document, GALLONS, with_overrides, with_plato};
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
    FixtureFile::new(
        "commands/calculators/fixtures/list-calculators.json",
        &[fixture],
    )
}

/// A recorded answer of `evaluate_calculator`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Fixture {
    name: String,
    decimal_separator: &'static str,
    /// The preferences in effect.
    preferences: Option<Document>,
    /// The brewer's default models for this calculator, by result id.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    default_models: BTreeMap<String, String>,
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
    /// Where the default models are stored.
    directory: TempDir,
    fixtures: Vec<Fixture>,
}

impl Recorder {
    fn new(
        device: &'static str,
        preferences: &UnitPreferences,
        decimal_separator: &'static str,
        language: &str,
    ) -> Self {
        let recorder = Self {
            device,
            decimal_separator,
            bench: Bench::started(preferences, decimal_separator, language),
            directory: tempfile::tempdir().expect("creates a directory"),
            fixtures: Vec::new(),
        };
        calculators::load_calculators(&registry(), &recorder.bench.session, &recorder.store());
        recorder
    }

    fn store(&self) -> CalculatorsStore {
        CalculatorsStore::new(self.directory.path().to_owned())
    }

    /// Makes `model` the brewer's default from here on.
    fn set_default_model(&self, calculator: &str, output: &str, model: &str) {
        let (session, store) = (&self.bench.session, self.store());
        calculators::set_default_model(&registry(), session, &store, calculator, output, model)
            .expect("the model is offered");
    }

    fn default_models(&self, calculator: &str) -> BTreeMap<String, String> {
        let state = self.bench.session.lock();
        let saved = state.calculators.as_ref().expect("are loaded");
        let saved = saved.get(calculator);
        saved.map_or_else(BTreeMap::new, |saved| saved.default_models.clone())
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
            default_models: self.default_models(calculator),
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

    /// Switches the fields' units, with a valid number and with one that is only valid in the new unit.
    fn switch_units(&mut self) {
        self.record("volume \"5\"", A, volume("5"), json!({}));
        let switched = held("gravity", 1.05, "sg", Some("plato"));
        self.record("gravity switched to °P", A, switched, json!({}));
        self.record("gravity \"12\"", A, gravity("12"), json!({}));
        let read_again = json!({ "gravity": { "entry": { "typed": "12" }, "unit": "plato" } });
        self.record("gravity \"12\" in °P", A, read_again, json!({}));
    }

    /// Fills in the whole form, then switches a unit and the model, as the keyboard-only run does (SPEC-0002 AC-24).
    fn fill_in_both(&mut self) {
        let with_volume =
            |gravity: Value| json!({ "volume": { "entry": { "typed": "5" } }, "gravity": gravity });
        for text in ["1", "1.", "1.0", "1.05", "1.050"] {
            let inputs = with_volume(json!({ "entry": { "typed": text } }));
            let name = format!("volume \"5\", gravity \"{text}\"");
            self.record(&name, A, inputs, json!({}));
        }
        let in_plato = with_volume(
            json!({ "entry": { "held": { "value": 1.05, "unit": "sg" } }, "unit": "plato" }),
        );
        self.record(
            "volume \"5\", gravity switched to °P",
            A,
            in_plato.clone(),
            json!({}),
        );
        let gentle = json!({ "temperature": { "model": "gentle" } });
        self.record(
            "volume \"5\", gravity in °P, gentle chosen",
            A,
            in_plato,
            gentle,
        );
    }

    /// Starts again with what was saved of a form, and leaves a form that has both one-off switches (SPEC-0002 AC-13, AC-32).
    fn restore(&mut self) {
        self.record("held gravity", A, held_gravity(), json!({}));
        let invalid = held("gravity", 1.35, "sg", None);
        self.record("held gravity out of range", A, invalid, json!({}));
        let switched = held("gravity", 1.05, "sg", Some("plato"));
        let gentle = json!({ "temperature": { "model": "gentle" } });
        self.record("gravity in °P, gentle chosen", A, switched, gentle);
        let both = json!({
            "volume": { "entry": { "typed": "" } },
            "gravity": { "entry": { "held": { "value": 1.05, "unit": "sg" } } },
        });
        self.record("held gravity, volume cleared", A, both, json!({}));
        let typed = json!({
            "volume": { "entry": { "typed": "" } },
            "gravity": { "entry": { "typed": "1.050" } },
        });
        self.record("gravity \"1.050\", volume cleared", A, typed, json!({}));
    }

    /// Chooses each model in the formula detail, with and without a result.
    fn switch_models(&mut self) {
        for model in ["steep", "gentle"] {
            let output = json!({ "temperature": { "model": model } });
            self.record(&format!("{model} chosen"), A, json!({}), output.clone());
            for text in ["1.050", "1.140"] {
                let name = format!("{model} chosen, gravity \"{text}\"");
                self.record(&name, A, gravity(text), output.clone());
            }
            let name = format!("{model} chosen, held gravity");
            self.record(&name, A, held_gravity(), output);
        }
    }
}

fn gravity(text: &str) -> Value {
    json!({ "gravity": { "entry": { "typed": text } } })
}

fn volume(text: &str) -> Value {
    json!({ "volume": { "entry": { "typed": text } } })
}

/// The one input `id`, holding a quantity, and switched to `shown_in` or else in its preferred unit.
fn held(id: &str, value: f64, unit: &str, shown_in: Option<&str>) -> Value {
    json!({ id: { "entry": { "held": { "value": value, "unit": unit } }, "unit": shown_in } })
}

const A: &str = "reference_a";
const B: &str = "reference_b";

fn evaluate_calculator() -> FixtureFile {
    let fixtures: Vec<Fixture> = [
        us(),
        us_with_model(),
        us_with_plato(),
        us_with_celsius(),
        metric(),
        metric_with_gallons(),
        german(),
    ]
    .into_iter()
    .flat_map(|recorder| recorder.fixtures)
    .collect();
    FixtureFile::new(
        "commands/calculators/fixtures/evaluate-calculator.json",
        &fixtures,
    )
}

fn us() -> Recorder {
    let preferences = UnitPreferences::new(UnitSystem::Us);
    let mut us = Recorder::new("US", &preferences, ".", "en-US");
    us.record("untouched", A, json!({}), json!({}));
    us.record("untouched", B, json!({}), json!({}));
    // A result, a warning, and an error, with everything on the way to them.
    us.type_gravity(A, &["1.050", "1.140", "1.350", "1.0.5"]);
    us.type_gravity(B, &["1.050", "1.140"]);
    us.record("below the scale", A, gravity("0.970"), json!({}));
    us.record("gravity cleared", A, gravity(""), json!({}));
    us.record("gravity cleared", B, gravity(""), json!({}));
    us.record(
        "volume cleared",
        A,
        json!({ "volume": { "entry": { "typed": "" } } }),
        json!({}),
    );
    us.record("not a number", A, gravity("abc"), json!({}));
    us.record(
        "one result is blocked",
        A,
        json!({ "volume": { "entry": { "typed": "-1" } }, "gravity": { "entry": { "typed": "1.050" } } }),
        json!({}),
    );
    for unit in ["C", "F"] {
        let output = json!({ "temperature": { "unit": unit } });
        us.record(&format!("result in °{unit}"), A, gravity("1.050"), output);
    }
    us.switch_units();
    us.switch_models();
    us.fill_in_both();
    us.restore();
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

/// A brewer who has chosen °C for temperatures.
fn us_with_celsius() -> Recorder {
    let celsius = (QuantityKind::Temperature, Unit::Celsius);
    let preferences = with_overrides(UnitSystem::Us, &[celsius]);
    let mut us = Recorder::new("US with °C", &preferences, ".", "en-US");
    us.record("gravity \"1.050\"", A, gravity("1.050"), json!({}));
    us
}

/// A brewer who has made the other model their default.
fn us_with_model() -> Recorder {
    let preferences = UnitPreferences::new(UnitSystem::Us);
    let mut us = Recorder::new("US with a default model", &preferences, ".", "en-US");
    us.set_default_model(A, "temperature", "gentle");
    us.record("untouched", A, json!({}), json!({}));
    us.record("held gravity", A, held_gravity(), json!({}));
    for text in ["1.050", "1.140"] {
        let name = format!("gravity \"{text}\"");
        us.record(&name, A, gravity(text), json!({}));
    }
    us.switch_models();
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
    metric.record("gravity \"1.050\"", A, gravity("1.050"), json!({}));
    let gallons = held("volume", 5.0, "gal", None);
    metric.record("volume held in gallons", A, gallons, json!({}));
    let liters = held("volume", 18.93, "l", None);
    metric.record("held volume", A, liters, json!({}));
    metric.record("volume \"18.93\"", A, volume("18.93"), json!({}));
    for unit in ["gal", "l"] {
        let name = format!("volume switched to {unit}");
        let switched = held("volume", 18.93, "l", Some(unit));
        metric.record(&name, A, switched, json!({}));
    }
    metric
}

/// A brewer who has chosen gallons for batch volumes.
fn metric_with_gallons() -> Recorder {
    let preferences = with_overrides(UnitSystem::Metric, &[GALLONS]);
    let mut metric = Recorder::new("Metric with gallons", &preferences, ".", "en-US");
    metric.record("untouched", A, json!({}), json!({}));
    let volume = held("volume", 18.93, "l", None);
    metric.record("held volume", A, volume, json!({}));
    metric
}

fn german() -> Recorder {
    let preferences = UnitPreferences::new(UnitSystem::Metric);
    let mut german = Recorder::new("Germany", &preferences, ",", "de-DE");
    german.record("untouched", A, json!({}), json!({}));
    german.type_gravity(A, &["1,050"]);
    let switched = held("gravity", 1.05, "sg", Some("plato"));
    german.record("gravity switched to °P", A, switched, json!({}));
    german
}

/// The same quantity on every device, which each one shows in its own unit.
fn held_gravity() -> Value {
    held("gravity", 1.05, "sg", None)
}
