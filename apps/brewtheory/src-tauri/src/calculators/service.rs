//! Listing and evaluating calculators for the UI: codes in, DTOs out. The engine is in `calculator`.

use super::dto::{CalculatorGroupDto, EvaluationDto, FormDto};
use crate::boundary::{ErrorDto, params};
use crate::calculator::{Calculator, Registry, Settings, evaluate};
use crate::session::Session;

/// The code for an id that isn't in the registry.
pub const UNKNOWN_CALCULATOR: &str = "calculators.unknown_calculator";

/// Every calculator, by group.
#[must_use]
pub fn list_calculators(registry: &Registry) -> Vec<CalculatorGroupDto> {
    registry
        .groups()
        .map(|(group, calculators)| CalculatorGroupDto::from_core(group, calculators))
        .collect()
}

/// The calculator with this id.
///
/// # Errors
/// `calculators.unknown_calculator` if there is none.
pub(super) fn find_calculator(
    registry: &Registry,
    id: &str,
) -> Result<&'static Calculator, ErrorDto> {
    registry
        .find(id)
        .ok_or_else(|| ErrorDto::new(UNKNOWN_CALCULATOR, params([("calculator", id.into())])))
}

/// Evaluates the calculator with the id `calculator` for `form`, with the session's preferences, default models, and
/// number format.
///
/// # Errors
/// As the `evaluate_calculator` command.
pub fn evaluate_calculator(
    registry: &Registry,
    session: &Session,
    calculator: &str,
    form: &FormDto,
) -> Result<EvaluationDto, ErrorDto> {
    let calculator = find_calculator(registry, calculator)?;
    let (number_format, preferences, default_models) = {
        let state = session.lock();
        let default_models = state.calculators.as_ref().map(|calculators| {
            let saved = calculators.get(calculator.id);
            saved.map_or_else(Default::default, |saved| saved.default_models.clone())
        });
        (
            state.number_format,
            state.preferences.clone(),
            default_models,
        )
    };
    // Units or models of our own choice would be wrong for a brewer who has chosen others.
    let (Some(preferences), Some(default_models)) = (preferences, default_models) else {
        return Err(ErrorDto::internal(
            &"a calculator was evaluated before the preferences and the saved state were loaded",
        ));
    };
    let form = form
        .to_core()
        .map_err(|error| ErrorDto::from_units(&error, number_format))?;
    let settings = Settings {
        preferences: &preferences,
        number_format,
        default_models: &default_models,
    };
    evaluate(calculator, &form, &settings)
        .map(|evaluation| EvaluationDto::from_core(&evaluation, number_format))
        .map_err(|error| ErrorDto::internal(&error))
}

// Release builds have no reference calculators.
#[cfg(all(test, debug_assertions))]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use bt_units::{NumberFormat, UnitPreferences, UnitSystem};
    use serde_json::{Value, json};

    /// The answer as the UI gets it, for a metric brewer with this decimal separator.
    fn answer(separator: &str, calculator: &str, form: Value) -> Result<Value, ErrorDto> {
        let session = Session::default();
        session.lock().number_format = NumberFormat::from_decimal_separator(separator);
        session.lock().preferences = Some(UnitPreferences::new(UnitSystem::Metric));
        session.lock().calculators = Some(BTreeMap::new());
        let form = serde_json::from_value(form).expect("is a form");
        evaluate_calculator(&crate::registry(), &session, calculator, &form)
            .map(|evaluation| serde_json::to_value(evaluation).expect("serializes"))
    }

    fn typed(gravity: &str) -> Value {
        json!({ "inputs": { "gravity": { "entry": { "typed": gravity } } }, "outputs": {} })
    }

    #[test]
    fn lists_every_calculator_with_what_its_screen_offers() {
        // SPEC-0002 AC-1.
        let groups = list_calculators(&crate::registry());
        let [group] = groups.as_slice() else {
            panic!("one group: {groups:?}");
        };
        assert_eq!(group.name, "Development");
        let ids: Vec<&str> = group.calculators.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, ["reference_a", "reference_b"]);
        for calculator in &group.calculators {
            assert!(!calculator.name.is_empty() && !calculator.description.is_empty());
        }
        let [temperature, extract] = group.calculators[0].outputs.as_slice() else {
            panic!("two results");
        };
        let models: Vec<&str> = temperature.models.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(models, ["steep", "gentle"]); // The recommended one is first.
        assert_eq!(temperature.units.len(), 2);
        assert!(extract.models.is_empty());
        assert_eq!(extract.units.len(), 1);
    }

    #[test]
    fn answers_every_keystroke() {
        // SPEC-0002 AC-7 at the boundary.
        for text in ["1", "1.", "1.0", "1.05", "1.050"] {
            let answer = answer(".", "reference_a", typed(text)).expect("evaluates");
            assert_eq!(answer["inputs"][1]["text"], text);
            assert_eq!(answer["outputs"][0]["outcome"]["state"], "value", "{text}");
        }
        let answer = answer(",", "reference_a", typed("1,05")).expect("evaluates");
        assert_eq!(
            answer["inputs"][1]["quantity"],
            json!({ "value": 1.05, "unit": "sg" })
        );
        assert_eq!(answer["outputs"][0]["outcome"]["number"], "70,0");
        assert_eq!(
            answer["outputs"][0]["unit"],
            json!({ "unit": "C", "label": "°C" })
        );
    }

    #[test]
    fn a_formula_has_its_detail() {
        // SPEC-0002 AC-10.
        let answer = answer(".", "reference_a", typed("1.140")).expect("evaluates");
        let model = &answer["outputs"][0]["model"];
        assert_eq!(model["name"], "Steep test model");
        assert_eq!(model["formula"], "T = V + 1000 × (SG − 1)");
        assert_eq!(
            model["variables"][1],
            json!({ "symbol": "V", "meaning": "Volume", "unit": { "unit": "l", "label": "L" } })
        );
        assert_eq!(model["validated"][0]["input"], "gravity");
        assert_eq!(model["validated"][0]["range"]["maxDisplay"], "1.129");
        let warning = &answer["outputs"][0]["outcome"]["warnings"][0];
        assert_eq!(warning["code"], "calc.outside_validated_range");
        assert_eq!(warning["params"]["input"], "gravity");
    }

    #[test]
    fn a_unit_conversion_has_its_detail_and_a_name() {
        // SPEC-0002 AC-11 and R-18.
        let answer = answer(".", "reference_a", typed("1.050")).expect("evaluates");
        let model = &answer["outputs"][1]["model"];
        assert_eq!(model["id"], "gravity.buhl_2023_eq41");
        assert_eq!(model["name"], "Buhl cubic");
        assert_eq!(model["formula"], Value::Null);
        assert!(
            model["source"]
                .as_str()
                .is_some_and(|source| source.contains("Buhl"))
        );
        assert_eq!(
            model["notes"],
            json!(["conversion.apparent_extract_below_1000"])
        );
        assert_eq!(model["validated"][0]["range"]["minDisplay"], "1.000");
    }

    #[test]
    fn what_the_brewer_typed_is_an_error_of_the_field_only() {
        let answer = answer(".", "reference_a", typed("1.350")).expect("evaluates");
        let field = &answer["inputs"][1];
        assert_eq!(field["error"]["code"], "units.out_of_range");
        assert_eq!(field["quantity"], json!({ "value": 1.35, "unit": "sg" }));
        assert_eq!(
            answer["outputs"][0]["outcome"],
            json!({ "state": "blocked", "inputs": ["gravity"] })
        );
    }

    #[test]
    fn a_mistake_in_the_request_is_a_coded_error() {
        let code = |calculator, form| answer(".", calculator, form).expect_err("fails").code;
        assert_eq!(code("mystery", typed("")), UNKNOWN_CALCULATOR);
        let output = |choice: Value| json!({ "inputs": {}, "outputs": { "temperature": choice } });
        let unit = output(json!({ "unit": "xyz" }));
        assert_eq!(code("reference_a", unit), "units.unknown_unit");
        let model = output(json!({ "model": "mystery" }));
        assert_eq!(code("reference_a", model), ErrorDto::INTERNAL);
    }

    #[test]
    fn nothing_is_evaluated_before_the_preferences_and_the_saved_state_are_loaded() {
        let form = serde_json::from_value(typed("1.050")).expect("is a form");
        let without_preferences = Session::default();
        without_preferences.lock().calculators = Some(BTreeMap::new());
        let without_state = Session::default();
        without_state.lock().preferences = Some(UnitPreferences::new(UnitSystem::Metric));
        for session in [without_preferences, without_state] {
            let answer = evaluate_calculator(&crate::registry(), &session, "reference_a", &form);
            assert_eq!(answer.expect_err("fails").code, ErrorDto::INTERNAL);
        }
    }
}
