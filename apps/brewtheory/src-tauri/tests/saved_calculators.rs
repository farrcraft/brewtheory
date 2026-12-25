//! Keeping the calculators' inputs and default models on the device (PLAN-0004/T7), with the file in a temporary directory.

#![cfg(debug_assertions)] // Release builds have no reference calculators.

use std::fs;
use std::path::PathBuf;
use std::thread;

use brewtheory_lib::boundary::ErrorDto;
use brewtheory_lib::calculators::{
    CalculatorsStore, SavedInputsDto, evaluate_calculator, load_calculators, reset_default_model,
    save_calculator_inputs, set_default_model,
};
use brewtheory_lib::registry;
use brewtheory_lib::session::Session;
use bt_units::{UnitPreferences, UnitSystem};
use serde_json::{Value, json};
use tempfile::TempDir;

const A: &str = "reference_a";
const B: &str = "reference_b";

/// A device: its file, and the app running on it.
struct Device {
    directory: TempDir,
    store: CalculatorsStore,
    session: Session,
    /// The inputs that the app restored when it started.
    restored: Value,
}

impl Device {
    /// The app's first launch.
    fn new() -> Self {
        Self::with(None)
    }

    /// Starts the app with this content in its file.
    fn with(content: Option<&str>) -> Self {
        let directory = tempfile::tempdir().expect("creates a directory");
        if let Some(content) = content {
            fs::write(directory.path().join("calculators.json"), content).expect("writes");
        }
        Self {
            store: CalculatorsStore::new(directory.path().to_owned()),
            directory,
            session: Session::default(),
            restored: Value::Null,
        }
        .restart()
    }

    fn restart(mut self) -> Self {
        self.session = Session::default();
        self.session.lock().preferences = Some(UnitPreferences::new(UnitSystem::Metric));
        let restored = load_calculators(&registry(), &self.session, &self.store);
        self.restored = serde_json::to_value(restored).expect("serializes");
        self
    }

    fn path(&self) -> PathBuf {
        self.directory.path().join("calculators.json")
    }

    fn stored(&self) -> Value {
        serde_json::from_slice(&fs::read(self.path()).expect("reads")).expect("is JSON")
    }

    fn save(&self, calculator: &str, inputs: Value) -> Result<(), ErrorDto> {
        let inputs: SavedInputsDto = serde_json::from_value(inputs).expect("are inputs");
        save_calculator_inputs(&registry(), &self.session, &self.store, calculator, &inputs)
    }

    fn set_model(&self, calculator: &str, output: &str, model: &str) -> Result<(), ErrorDto> {
        let registry = registry();
        set_default_model(
            &registry,
            &self.session,
            &self.store,
            calculator,
            output,
            model,
        )
    }

    fn reset_model(&self, calculator: &str, output: &str) -> Result<(), ErrorDto> {
        reset_default_model(&registry(), &self.session, &self.store, calculator, output)
    }

    /// Opens a calculator as the UI does: with its restored inputs, or else untouched.
    fn open(&self, calculator: &str) -> Value {
        let restored = self.restored.get(calculator).and_then(Value::as_object);
        let inputs: serde_json::Map<String, Value> = restored
            .into_iter()
            .flatten()
            .map(|(id, saved)| {
                let entry = match saved {
                    Value::Null => json!({ "typed": "" }),
                    held => json!({ "held": held }),
                };
                (id.clone(), json!({ "entry": entry }))
            })
            .collect();
        let form = json!({ "inputs": inputs, "outputs": {} });
        let form = serde_json::from_value(form).expect("is a form");
        let answer = evaluate_calculator(&registry(), &self.session, calculator, &form);
        serde_json::to_value(answer.expect("evaluates")).expect("serializes")
    }

    /// The model in use for reference A's temperature, and the brewer's default.
    fn model(&self) -> (Value, Value) {
        let model = &self.open(A)["outputs"][0]["model"];
        (model["id"].clone(), model["brewersDefault"].clone())
    }
}

fn texts(answer: &Value) -> Vec<&str> {
    let inputs = answer["inputs"].as_array().expect("has inputs");
    inputs.iter().filter_map(|i| i["text"].as_str()).collect()
}

#[test]
fn the_first_launch_restores_nothing_and_writes_nothing() {
    let device = Device::new();
    assert_eq!(device.restored, json!({}));
    assert_eq!(texts(&device.open(A)), ["20.00", ""]);
    assert!(!device.path().exists());
}

#[test]
fn a_restart_restores_the_inputs_as_entered() {
    // SPEC-0002 AC-13 and AC-31.
    let device = Device::new();
    let inputs = json!({
        "volume": { "value": 5.0, "unit": "gal" },
        "gravity": { "value": 1.05, "unit": "sg" },
    });
    device.save(A, inputs.clone()).expect("saves");
    device
        .save(B, json!({ "gravity": { "value": 12.4, "unit": "plato" } }))
        .expect("saves");
    let device = device.restart();
    assert_eq!(device.restored[A], inputs);
    // Shown in the preferred units, from the quantity as entered.
    assert_eq!(texts(&device.open(A)), ["18.93", "1.050"]);
    assert_eq!(texts(&device.open(B)), ["1.050"]);
}

#[test]
fn an_emptied_field_stays_empty_and_an_untouched_one_starts_at_its_default() {
    let device = Device::new();
    device.save(A, json!({ "volume": null })).expect("saves");
    let device = device.restart();
    assert_eq!(texts(&device.open(A)), ["", ""]);
    // Clear saves a form without inputs.
    device.save(A, json!({})).expect("saves");
    assert_eq!(texts(&device.restart().open(A)), ["20.00", ""]);
}

#[test]
fn restoring_never_changes_a_number() {
    // Many restarts, each saving what the one before restored, must not drift by even the last bit.
    let mut seed = 0.1_f64;
    let mut device = Device::new();
    for _ in 0..200 {
        seed = (seed * 997.0 + 0.123_456_789).fract();
        let value = seed * 1.3e3;
        device
            .save(A, json!({ "volume": { "value": value, "unit": "l" } }))
            .expect("saves");
        device = device.restart();
        assert_eq!(device.restored[A]["volume"]["value"], json!(value));
    }
}

#[test]
fn a_value_that_the_limits_reject_is_restored_with_its_error() {
    // SPEC-0002 AC-32, R-34.
    let device = Device::new();
    let gravity = json!({ "value": 1.35, "unit": "sg" });
    device
        .save(A, json!({ "gravity": gravity }))
        .expect("saves");
    let device = device.restart();
    let field = &device.open(A)["inputs"][1];
    assert_eq!(field["text"], "1.350");
    assert_eq!(field["quantity"], gravity);
    assert_eq!(field["error"]["code"], "units.out_of_range");
}

#[test]
fn the_document_uses_the_stable_ids() {
    let device = Device::new();
    let inputs = json!({ "volume": null, "gravity": { "value": 1.05, "unit": "sg" } });
    device.save(A, inputs.clone()).expect("saves");
    device.set_model(A, "temperature", "gentle").expect("sets");
    assert_eq!(
        device.stored(),
        json!({
            "version": 1,
            "calculators": { A: { "inputs": inputs, "models": { "temperature": "gentle" } } },
        })
    );
}

#[test]
fn an_unusable_file_starts_every_calculator_afresh_and_can_be_replaced() {
    // SPEC-0002 AC-32.
    for content in [
        "",
        "{",
        "null",
        r#"{ "calculators": {} }"#,
        r#"{ "version": 1 }"#,
        r#"{ "version": 1, "calculators": [] }"#,
        r#"{ "version": 99, "calculators": { "reference_b": { "inputs": {}, "models": {} } } }"#,
        r#"{ "version": 99, "shape": "unknown" }"#,
    ] {
        let device = Device::with(Some(content));
        assert_eq!(device.restored, json!({}), "{content}");
        assert_eq!(texts(&device.open(A)), ["20.00", ""], "{content}");
        assert_eq!(fs::read_to_string(device.path()).expect("reads"), content);

        let inputs = json!({ "gravity": { "value": 1.05, "unit": "sg" } });
        device.save(A, inputs.clone()).expect("saves");
        assert_eq!(device.restart().restored, json!({ A: inputs }), "{content}");
    }
}

#[test]
fn a_bad_entry_affects_only_its_calculator() {
    // SPEC-0002 AC-32, R-35.
    let good = json!({ "inputs": { "gravity": { "value": 1.05, "unit": "sg" } }, "models": {} });
    for bad in [
        json!(null),
        json!([]),
        json!({ "inputs": {} }),
        json!({ "inputs": { "gravity": "1.050" }, "models": {} }),
        json!({ "inputs": { "gravity": { "value": null, "unit": "sg" } }, "models": {} }),
        json!({ "inputs": { "gravity": { "value": 1.05, "unit": "xyz" } }, "models": {} }),
        json!({ "inputs": { "gravity": { "value": 1.05, "unit": "l" } }, "models": {} }),
        json!({ "inputs": { "mass": { "value": 1.0, "unit": "kg" } }, "models": {} }),
        json!({ "inputs": {}, "models": { "temperature": 1 } }),
    ] {
        let calculators = json!({ A: bad, B: good, "removed": good });
        let document = json!({ "version": 1, "calculators": calculators });
        let device = Device::with(Some(&document.to_string()));
        assert_eq!(device.restored, json!({ B: good["inputs"] }), "{bad}");
        assert_eq!(texts(&device.open(A)), ["20.00", ""], "{bad}");
        assert_eq!(texts(&device.open(B)), ["1.050"], "{bad}");
    }
}

#[test]
fn a_default_model_is_used_until_it_is_reset() {
    // SPEC-0002 AC-33.
    let device = Device::new();
    assert_eq!(device.model(), (json!("steep"), Value::Null));
    device.set_model(A, "temperature", "gentle").expect("sets");
    assert_eq!(device.model(), (json!("gentle"), json!("gentle")));
    // Saving inputs keeps it, and so does a restart.
    device.save(A, json!({})).expect("saves");
    let device = device.restart();
    assert_eq!(device.model(), (json!("gentle"), json!("gentle")));

    device.reset_model(A, "temperature").expect("resets");
    assert_eq!(device.model(), (json!("steep"), Value::Null));
    assert_eq!(device.restart().model(), (json!("steep"), Value::Null));
}

#[test]
fn a_default_model_that_is_not_offered_any_more_is_the_recommended_one() {
    // SPEC-0002 AC-33, R-35. The inputs beside it are still restored.
    let inputs = json!({ "gravity": { "value": 1.05, "unit": "sg" } });
    let entry = json!({ "inputs": inputs, "models": { "temperature": "withdrawn" } });
    let document = json!({ "version": 1, "calculators": { A: entry } });
    let device = Device::with(Some(&document.to_string()));
    assert_eq!(device.model(), (json!("steep"), Value::Null));
    assert_eq!(device.restored[A], inputs);
}

#[test]
fn a_mistake_in_the_request_is_a_coded_error_and_stores_nothing() {
    let device = Device::new();
    let code = |result: Result<(), ErrorDto>| result.expect_err("is rejected").code;
    let unknown = "calculators.unknown_calculator";
    let gravity = |unit| json!({ "gravity": { "value": 1.0, "unit": unit } });
    assert_eq!(code(device.save("mystery", json!({}))), unknown);
    assert_eq!(code(device.set_model("mystery", "x", "y")), unknown);
    assert_eq!(code(device.reset_model("mystery", "x")), unknown);
    assert_eq!(code(device.save(A, gravity("xyz"))), "units.unknown_unit");
    assert_eq!(code(device.save(A, gravity("l"))), "units.unit_not_allowed");
    let mass = json!({ "mass": null });
    assert_eq!(code(device.save(A, mass)), ErrorDto::INTERNAL);
    for (output, model) in [
        ("temperature", "mystery"),
        ("mystery", "gentle"),
        ("extract", "gentle"), // A unit conversion has no models.
    ] {
        let result = device.set_model(A, output, model);
        assert_eq!(code(result), ErrorDto::INTERNAL, "{output}, {model}");
    }
    assert!(!device.path().exists());
}

#[test]
fn a_choice_that_cannot_be_saved_is_not_in_effect() {
    let device = Device::new();
    // A directory in the temporary file's place makes the save fail.
    let obstacle = device.directory.path().join("calculators.json.tmp");
    fs::create_dir(&obstacle).expect("creates");
    let error = device.set_model(A, "temperature", "gentle");
    assert_eq!(error.expect_err("fails").code, "calculators.save_failed");
    assert_eq!(device.model(), (json!("steep"), Value::Null));
    fs::remove_dir(&obstacle).expect("removes");
    device.save(A, json!({})).expect("saves");
    assert_eq!(device.restart().model(), (json!("steep"), Value::Null));
}

#[test]
fn a_change_before_loading_is_refused_and_keeps_the_stored_file() {
    let mut device = Device::new();
    let inputs = json!({ "gravity": { "value": 1.05, "unit": "sg" } });
    device.save(A, inputs.clone()).expect("saves");
    device.session = Session::default();
    let error = device.save(B, json!({})).expect_err("is refused");
    assert_eq!(error.code, ErrorDto::INTERNAL);
    assert_eq!(device.restart().restored, json!({ A: inputs }));
}

#[test]
fn changes_at_the_same_time_all_last() {
    let device = Device::new();
    let gravity = json!({ "gravity": { "value": 1.05, "unit": "sg" } });
    thread::scope(|scope| {
        scope.spawn(|| device.save(A, gravity.clone()).expect("saves"));
        scope.spawn(|| device.save(B, gravity.clone()).expect("saves"));
        scope.spawn(|| device.set_model(A, "temperature", "gentle").expect("sets"));
    });
    let device = device.restart();
    assert_eq!(device.restored, json!({ A: gravity, B: gravity }));
    assert_eq!(device.model(), (json!("gentle"), json!("gentle")));
}
