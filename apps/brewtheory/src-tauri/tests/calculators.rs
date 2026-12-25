//! Evaluating calculators, on the two reference calculators (PLAN-0004/T5), and checks of every definition in the registry.
//!
//! Reference A computes T = V + 1000 × (SG − 1) in °C, or 500 with its other model, and starts at 20 L.

#![cfg(debug_assertions)] // Release builds have no reference calculators.
#![allow(clippy::too_many_lines)] // ADR-0008 exempts tests from the limit.

use std::collections::{BTreeMap, BTreeSet};

use brewtheory_lib::calculator::{
    Calculator, Entry, EvaluateError, Evaluation, FieldState, Form, Group, InputRequest, Method,
    Outcome, Output, OutputAnswer, OutputRequest, OutputScale, OutputWarning, RawQuantity,
    Registry, Settings, Subject, evaluate,
};
use brewtheory_lib::registry;
use bt_calc::{CalcWarning, MarkerPlace, ScaleSpec};
use bt_units::{
    NumberFormat, QuantityKind, Unit, UnitPreferences, UnitSystem, UnitsError, ValidatedRange,
};

const A: &str = "reference_a";
const B: &str = "reference_b";

/// The brewer's settings, and a form to fill in.
struct Bench {
    calculator: &'static Calculator,
    form: Form,
    preferences: UnitPreferences,
    number_format: NumberFormat,
    default_models: BTreeMap<String, String>,
}

impl Bench {
    /// An untouched form, with Metric units and a "." locale.
    fn new(id: &str) -> Self {
        Self {
            calculator: registry().find(id).expect("is registered"),
            form: Form::default(),
            preferences: UnitPreferences::new(UnitSystem::Metric),
            number_format: NumberFormat::default(),
            default_models: BTreeMap::new(),
        }
    }

    fn entry(mut self, id: &str, entry: Entry, unit: Option<Unit>) -> Self {
        let request = InputRequest { entry, unit };
        self.form.inputs.insert(id.to_owned(), request);
        self
    }

    fn typed(self, id: &str, text: &str) -> Self {
        self.entry(id, Entry::Typed(text.to_owned()), None)
    }

    fn held(self, id: &str, value: f64, from: Unit, shown_in: Option<Unit>) -> Self {
        self.entry(id, Entry::Held(RawQuantity::new(value, from)), shown_in)
    }

    fn output(mut self, id: &str, unit: Option<Unit>, model: Option<&str>) -> Self {
        let model = model.map(str::to_owned);
        let request = OutputRequest { unit, model };
        self.form.outputs.insert(id.to_owned(), request);
        self
    }

    fn try_evaluate(&self) -> Result<Evaluation, EvaluateError> {
        let settings = Settings {
            preferences: &self.preferences,
            number_format: self.number_format,
            default_models: &self.default_models,
        };
        evaluate(self.calculator, &self.form, &settings)
    }

    fn evaluate(&self) -> Evaluation {
        self.try_evaluate().expect("evaluates")
    }
}

/// The range, the value, and the subject of the only warning.
fn range_warning(warnings: &[OutputWarning]) -> (ValidatedRange, f64, Option<Subject>) {
    match warnings {
        [
            OutputWarning {
                warning: CalcWarning::OutsideValidatedRange { range, actual },
                subject,
            },
        ] => (*range, *actual, *subject),
        other => panic!("one range warning: {other:?}"),
    }
}

/// The number shown and the warnings of a result that has a value.
fn shown(output: &OutputAnswer) -> (&str, &[OutputWarning]) {
    match &output.outcome {
        Outcome::Value {
            number, warnings, ..
        } => (number, warnings),
        other => panic!("{} has no value: {other:?}", output.id),
    }
}

fn labels(output: &OutputAnswer) -> Vec<String> {
    let scale = output.scale.as_ref().expect("has a scale");
    let labels = scale.graduations.iter().filter_map(|g| g.label.clone());
    labels.collect()
}

fn marker(output: &OutputAnswer) -> Option<(f64, MarkerPlace)> {
    let marker = output.scale.as_ref().expect("has a scale").marker;
    marker.map(|marker| (marker.position.round(), marker.place))
}

#[test]
fn an_untouched_form_shows_defaults_and_names_what_is_missing() {
    // SPEC-0002 AC-6, and R-8 for the default.
    let answer = Bench::new(A).evaluate();
    let texts: Vec<_> = answer
        .inputs
        .iter()
        .map(|i| (i.text.as_str(), i.unit))
        .collect();
    assert_eq!(texts, [("20.00", Unit::Liter), ("", Unit::Sg)]);
    for output in &answer.outputs {
        assert_eq!(output.outcome, Outcome::Missing(vec!["gravity"]));
    }
    // An emptied field stays empty: its default doesn't come back.
    let answer = Bench::new(A).typed("volume", " ").evaluate();
    let primary = &answer.outputs[0];
    assert_eq!(primary.outcome, Outcome::Missing(vec!["volume", "gravity"]));
    // The scale is already there, without a marker (AC-40).
    assert_eq!(labels(primary), ["0", "20", "40", "60", "80", "100"]);
    assert_eq!(marker(primary), None);
}

#[test]
fn a_valid_form_has_every_result() {
    // SPEC-0002 AC-7.
    let answer = Bench::new(A).typed("gravity", "1.050").evaluate();
    let [temperature, extract] = answer.outputs.as_slice() else {
        panic!("two results");
    };
    assert_eq!(shown(temperature), ("70.0", &[][..]));
    assert_eq!(temperature.unit, Unit::Celsius);
    assert_eq!(marker(temperature), Some((70.0, MarkerPlace::Within)));
    assert_eq!(shown(extract), ("12.4", &[][..]));
    assert_eq!(extract.unit, Unit::Plato);
    assert!(extract.scale.is_none() && extract.model.is_none());
    let conversion = extract.conversion.expect("is a conversion");
    assert_eq!(conversion.model, "gravity.buhl_2023_eq41");
}

#[test]
fn an_invalid_input_blocks_only_the_results_that_need_it() {
    // SPEC-0002 AC-8.
    let bench = Bench::new(A).typed("gravity", "1.050");
    let answer = bench.typed("volume", "-1").evaluate();
    assert!(matches!(
        answer.inputs[0].state,
        FieldState::Invalid(UnitsError::OutOfRange { .. })
    ));
    assert_eq!(answer.outputs[0].outcome, Outcome::Blocked(vec!["volume"]));
    assert_eq!(marker(&answer.outputs[0]), None);
    assert_eq!(shown(&answer.outputs[1]).0, "12.4");
    // An empty field is named before an invalid one, because it is what to fill in next.
    let answer = Bench::new(A).typed("volume", "-1").evaluate();
    assert_eq!(answer.outputs[0].outcome, Outcome::Missing(vec!["gravity"]));
}

#[test]
fn text_that_is_not_a_number_is_an_error_and_an_empty_field_is_not() {
    // SPEC-0001 AC-14. An empty field is missing instead (SPEC-0002 R-10).
    for text in ["abc", "NaN", "Infinity", "1.0.5"] {
        let answer = Bench::new(A).typed("gravity", text).evaluate();
        let field = &answer.inputs[1];
        let error = UnitsError::NotANumber { unit: Unit::Sg };
        assert_eq!(field.state, FieldState::Invalid(error), "{text}");
        assert_eq!((field.text.as_str(), field.quantity()), (text, None));
        for output in &answer.outputs {
            assert_eq!(output.outcome, Outcome::Blocked(vec!["gravity"]));
        }
    }
    let answer = Bench::new(A).typed("gravity", "").evaluate();
    assert_eq!(answer.inputs[1].state, FieldState::Missing);
}

#[test]
fn an_error_states_the_limit_in_the_unit_of_the_field() {
    // SPEC-0001 AC-15, SPEC-0002 AC-15.
    let limits = |unit| {
        let entry = Entry::Typed("99".to_owned());
        let answer = Bench::new(A).entry("gravity", entry, Some(unit)).evaluate();
        let FieldState::Invalid(error) = &answer.inputs[1].state else {
            panic!("99 is out of range in {unit}");
        };
        error
            .limits_display(NumberFormat::default())
            .expect("has limits")
            .max
    };
    assert_eq!(limits(Unit::Sg).as_deref(), Some("1.300"));
    assert!(limits(Unit::Plato).expect("has a maximum").ends_with("°P"));
}

#[test]
fn a_gravity_outside_the_validated_range_warns_and_still_has_a_result() {
    // SPEC-0002 AC-9. AC-39: the scale marks nothing for a limit on an input.
    let answer = Bench::new(A).typed("gravity", "1.140").evaluate();
    let (number, warnings) = shown(&answer.outputs[0]);
    assert_eq!(number, "160.0");
    let (range, actual, subject) = range_warning(warnings);
    assert_eq!(
        (range.min, range.max, range.unit),
        (1.0, 1.129_13, Unit::Sg)
    );
    assert_eq!((actual, subject), (1.14, Some(Subject::Input("gravity"))));
    let scale = answer.outputs[0].scale.as_ref().expect("has a scale");
    assert!(scale.untested.is_empty());
    assert_eq!(shown(&answer.outputs[1]).1.len(), 1);
    // Converting the input and computing with it both check the range. It is reported once.
    let held = Bench::new(A).held("gravity", 40.0, Unit::Plato, None);
    assert_eq!(shown(&held.evaluate().outputs[0]).1.len(), 1);
}

#[test]
fn a_range_is_stated_in_the_unit_of_what_it_limits() {
    // SPEC-0002 R-12 and R-16: the models state their ranges in SG and °C.
    let near = |actual: f64, expected: f64| {
        assert!(
            (actual - expected).abs() < 0.05,
            "{actual} isn't {expected}"
        );
    };
    let answer = Bench::new(A)
        .held("gravity", 1.140, Unit::Sg, Some(Unit::Plato))
        .output("temperature", Some(Unit::Fahrenheit), Some("gentle"))
        .evaluate();
    let [temperature, extract] = answer.outputs.as_slice() else {
        panic!("two results");
    };
    let ranges: Vec<_> = temperature
        .validated
        .iter()
        .map(|validated| (validated.subject, validated.unit))
        .collect();
    let gravity = Subject::Input("gravity");
    assert_eq!(
        ranges,
        [(gravity, Unit::Plato), (Subject::Output, Unit::Fahrenheit)]
    );
    near(temperature.validated[1].limits.max.expect("has one"), 140.0);
    // 90 °C is beyond the model's 60 °C, and so is the gravity beyond its own range.
    let [about_gravity, about_result] = shown(temperature).1 else {
        panic!("two warnings: {temperature:?}");
    };
    let (range, actual, subject) = range_warning(std::slice::from_ref(about_gravity));
    assert_eq!((range.unit, subject), (Unit::Plato, Some(gravity)));
    near(range.min, 0.0);
    near(range.max, 30.0);
    near(actual, 32.2);
    let (range, actual, subject) = range_warning(std::slice::from_ref(about_result));
    assert_eq!(
        (range.unit, subject),
        (Unit::Fahrenheit, Some(Subject::Output))
    );
    near(range.min, 68.0);
    near(actual, 194.0);
    // A conversion's range limits its input.
    let (range, _, subject) = range_warning(shown(extract).1);
    assert_eq!((range.unit, subject), (Unit::Plato, Some(gravity)));
    assert_eq!(extract.validated[0].unit, Unit::Plato);
    // The range is part of the formula detail without a value too, in the unit of the empty field.
    let empty = Bench::new(A).evaluate();
    assert_eq!(empty.outputs[0].validated[0].unit, Unit::Sg);
}

#[test]
fn a_field_says_whether_it_takes_negative_numbers() {
    // SPEC-0002 R-23. A gravity can be below zero in °P, but not in SG.
    let allows = |unit| {
        let entry = Entry::Typed(String::new());
        let answer = Bench::new(A).entry("gravity", entry, Some(unit)).evaluate();
        answer.inputs[1].allows_negative()
    };
    assert!(!allows(Unit::Sg));
    assert!(allows(Unit::Plato));
}

#[test]
fn a_model_that_limits_the_result_marks_the_scale_and_warns() {
    // SPEC-0002 AC-39.
    let gentle = |gravity| {
        Bench::new(A)
            .typed("gravity", gravity)
            .output("temperature", None, Some("gentle"))
            .evaluate()
    };
    let inside = gentle("1.050");
    assert_eq!(shown(&inside.outputs[0]), ("45.0", &[][..]));
    let regions = &inside.outputs[0].scale.as_ref().expect("a scale").untested;
    let regions: Vec<_> = regions.iter().map(|r| (r.start, r.end)).collect();
    assert_eq!(regions, [(0.0, 20.0), (60.0, 100.0)]);
    let outside = gentle("1.100");
    let (number, warnings) = shown(&outside.outputs[0]);
    assert_eq!((number, warnings.len()), ("70.0", 1));
}

#[test]
fn the_scale_stays_put_and_shows_values_beyond_it() {
    // SPEC-0002 AC-36 and AC-38.
    let cases = [
        ("1.080", None, "100.0", (100.0, MarkerPlace::Within)),
        ("1.100", None, "120.0", (100.0, MarkerPlace::Above)),
        ("0.970", None, "-10.0", (0.0, MarkerPlace::Below)),
        ("1.080", Some("gentle"), "60.0", (60.0, MarkerPlace::Within)),
    ];
    for (gravity, model, number, place) in cases {
        let bench = Bench::new(A).typed("gravity", gravity);
        let answer = bench.output("temperature", None, model).evaluate();
        let primary = &answer.outputs[0];
        assert_eq!(shown(primary).0, number);
        assert_eq!(marker(primary), Some(place), "{gravity}");
        assert_eq!(labels(primary), ["0", "20", "40", "60", "80", "100"]);
    }
    let above = Bench::new(A).typed("gravity", "1.100").evaluate();
    assert!(shown(&above.outputs[0]).1.is_empty());
}

#[test]
fn the_scale_follows_the_unit_of_the_result() {
    // SPEC-0002 AC-37.
    let answer = Bench::new(A)
        .typed("gravity", "1.050")
        .output("temperature", Some(Unit::Fahrenheit), None)
        .evaluate();
    assert_eq!(shown(&answer.outputs[0]).0, "158.0");
    assert_eq!(
        labels(&answer.outputs[0]),
        ["30", "60", "90", "120", "150", "180", "210"]
    );
}

#[test]
fn the_model_is_the_requested_one_or_the_default_or_the_recommended_one() {
    // SPEC-0002 AC-16, AC-17, and the choice behind AC-33.
    let cases = [
        // (one-off choice, brewer's default) → (model, recommended, brewer's default)
        (None, None, ("steep", true, None)),
        (Some("gentle"), None, ("gentle", false, None)),
        (None, Some("gentle"), ("gentle", false, Some("gentle"))),
        (
            Some("steep"),
            Some("gentle"),
            ("steep", true, Some("gentle")),
        ),
        (None, Some("withdrawn"), ("steep", true, None)),
    ];
    for (one_off, default, expected) in cases {
        let mut bench = Bench::new(A).output("temperature", None, one_off);
        if let Some(default) = default {
            let entry = ("temperature".to_owned(), default.to_owned());
            bench.default_models.extend([entry]);
        }
        let chosen = bench.evaluate().outputs[0].model.expect("has a model");
        let actual = (
            chosen.model.id,
            chosen.is_recommended,
            chosen.brewers_default,
        );
        assert_eq!(actual, expected);
    }
}

#[test]
fn a_result_with_one_model_offers_no_other_and_may_have_no_scale() {
    // SPEC-0002 AC-18 and AC-35.
    let answer = Bench::new(B).typed("gravity", "1.050").evaluate();
    let [extract] = answer.outputs.as_slice() else {
        panic!("one result");
    };
    assert_eq!(shown(extract).0, "12.4");
    assert!(extract.scale.is_none());
    assert_eq!(extract.model.expect("has a model").model.name, "Buhl cubic");
    let method = &registry().find(B).expect("is registered").primary.method;
    assert!(matches!(
        method,
        Method::Formula {
            alternatives: [],
            ..
        }
    ));
}

#[test]
fn switching_a_unit_there_and_back_shows_the_same_value() {
    // SPEC-0001 AC-23. The held quantity never changes, so nothing can drift.
    let switched = |unit| {
        let bench = Bench::new(A).held("volume", 18.93, Unit::Liter, unit);
        let field = bench.evaluate().inputs.swap_remove(0);
        assert_eq!(field.quantity(), Some(RawQuantity::new(18.93, Unit::Liter)));
        (field.text, field.unit)
    };
    let gallons = ("5.00".to_owned(), Unit::UsGallon);
    assert_eq!(switched(Some(Unit::UsGallon)), gallons);
    assert_eq!(switched(None), ("18.93".to_owned(), Unit::Liter));
}

#[test]
fn a_preference_change_redisplays_the_same_quantities() {
    // SPEC-0001 AC-24.
    let mut bench = Bench::new(A).held("gravity", 1.050, Unit::Sg, None);
    let before = bench.evaluate();
    bench.preferences.set_system(UnitSystem::Us);
    let plato = bench
        .preferences
        .set_override(QuantityKind::Gravity, Unit::Plato);
    plato.expect("°P is a unit of gravity");
    let after = bench.evaluate();
    let texts: Vec<_> = after.inputs.iter().map(|i| i.text.as_str()).collect();
    assert_eq!(texts, ["5.28", "12.4"]);
    assert_eq!(shown(&before.outputs[0]).0, "70.0");
    assert_eq!(shown(&after.outputs[0]).0, "158.0");
    for (before, after) in before.inputs.iter().zip(&after.inputs) {
        assert_eq!(before.quantity(), after.quantity());
    }
}

#[test]
fn a_held_value_outside_the_limits_keeps_its_unit_and_its_error() {
    // SPEC-0002 R-34; PLAN-0004 § Stored calculator state.
    let bench = Bench::new(A).held("gravity", 1.350, Unit::Sg, Some(Unit::Plato));
    let field = &bench.evaluate().inputs[1];
    assert_eq!((field.text.as_str(), field.unit), ("1.350", Unit::Sg));
    assert!(matches!(field.state, FieldState::Invalid(_)));
    assert_eq!(field.quantity(), Some(RawQuantity::new(1.350, Unit::Sg)));
}

#[test]
fn numbers_follow_the_locale_except_text_being_typed() {
    let mut bench = Bench::new(A).typed("gravity", "1.050");
    bench.number_format = NumberFormat::from_decimal_separator(",");
    let answer = bench.evaluate();
    assert_eq!(answer.inputs[0].text, "20,00");
    assert_eq!(answer.inputs[1].text, "1.050");
    assert_eq!(shown(&answer.outputs[0]).0, "70,0");
}

#[test]
fn valid_inputs_without_a_result_fail_only_that_result() {
    // 1e308 gallons is a number, but not in litres.
    let bench = Bench::new(A).typed("gravity", "1.050");
    let huge = Entry::Typed("9".repeat(308));
    let answer = bench.entry("volume", huge, Some(Unit::UsGallon)).evaluate();
    assert!(matches!(answer.outputs[0].outcome, Outcome::Failed(_)));
    assert_eq!(shown(&answer.outputs[1]).0, "12.4");
}

#[test]
fn a_mistake_in_the_request_is_an_error() {
    let error = |bench: Bench| bench.try_evaluate().expect_err("is a mistake");
    assert_eq!(
        error(Bench::new(A).typed("mass", "1")),
        EvaluateError::UnknownInput("mass".to_owned())
    );
    assert_eq!(
        error(Bench::new(A).output("mass", None, None)),
        EvaluateError::UnknownOutput("mass".to_owned())
    );
    for output in ["temperature", "extract"] {
        assert_eq!(
            error(Bench::new(A).output(output, None, Some("mystery"))),
            EvaluateError::UnknownModel("mystery".to_owned())
        );
    }
    let not_offered = |id, unit| EvaluateError::UnitNotOffered { id, unit };
    assert_eq!(
        error(Bench::new(A).held("gravity", 1.0, Unit::Liter, None)),
        not_offered("gravity", Unit::Liter)
    );
    // A result with a fixed unit can't be switched.
    assert_eq!(
        error(Bench::new(A).output("extract", Some(Unit::Sg), None)),
        not_offered("extract", Unit::Sg)
    );
}

#[test]
fn the_registry_lists_calculators_by_group() {
    let registry = registry();
    let groups: Vec<_> = registry
        .groups()
        .map(|(group, calculators)| (group, calculators.iter().map(|c| c.id).collect::<Vec<_>>()))
        .collect();
    assert_eq!(groups, [(Group::Development, vec![A, B])]);
    assert!(registry.find("mystery").is_none());
}

#[test]
fn groups_are_in_the_order_of_the_home_screen() {
    // SPEC-0002 R-1. No group but the last has calculators yet, so this makes some up.
    static YEAST: Calculator = made_up("yeast", Group::Yeast);
    static CARBONATION: Calculator = made_up("carbonation", Group::Carbonation);
    static GRAVITY: Calculator = made_up("gravity", Group::GravityAndAbv);
    static VOLUME: Calculator = made_up("volume", Group::UnitConversion);
    static MASS: Calculator = made_up("mass", Group::UnitConversion);
    let registry = Registry::new(vec![&YEAST, &VOLUME, &CARBONATION, &GRAVITY, &MASS]);
    let ids: Vec<_> = registry.calculators().map(|c| c.id).collect();
    assert_eq!(ids, ["volume", "mass", "gravity", "carbonation", "yeast"]);
    assert_eq!(registry.groups().count(), 4);
}

const fn made_up(id: &'static str, group: Group) -> Calculator {
    Calculator {
        id,
        name: id,
        group,
        description: "",
        inputs: &[],
        primary: Output {
            id: "same",
            label: "",
            kind: QuantityKind::Gravity,
            fixed_unit: None,
            method: Method::Conversion { input: "none" },
        },
        scale: OutputScale::None { reason: "" },
        secondary: &[],
    }
}

/// A value of `kind` that every model in the registry should compute with.
fn sample(kind: QuantityKind) -> RawQuantity {
    match kind {
        QuantityKind::Gravity => RawQuantity::new(1.050, Unit::Sg),
        _ => RawQuantity::new(10.0, kind.metric_default()),
    }
}

/// Every calculator, with every model and in every unit, has a result for ordinary inputs, and each of its scales can be
/// built. This finds mistakes in a definition, which are otherwise found when a brewer opens the calculator.
#[test]
fn every_definition_evaluates() {
    for calculator in registry().calculators() {
        for output in calculator.outputs() {
            let mut models = vec![None];
            if let Method::Formula {
                recommended,
                alternatives,
                ..
            } = &output.method
            {
                models.push(Some(recommended.id));
                models.extend(alternatives.iter().map(|model| Some(model.id)));
            }
            for &model in &models {
                for &unit in output.units() {
                    let mut bench = Bench::new(calculator.id).output(output.id, Some(unit), model);
                    for input in calculator.inputs {
                        let RawQuantity { value, unit } = sample(input.kind);
                        bench = bench.held(input.id, value, unit, None);
                    }
                    let answer = bench.evaluate();
                    for output in &answer.outputs {
                        shown(output);
                    }
                }
            }
        }
    }
}

#[test]
fn every_definition_is_consistent() {
    let registry = registry();
    let distinct = |ids: Vec<&'static str>| {
        let count = ids.len();
        assert_eq!(ids.iter().collect::<BTreeSet<_>>().len(), count, "{ids:?}");
    };
    distinct(registry.calculators().map(|c| c.id).collect());
    for calculator in registry.calculators() {
        distinct(calculator.inputs.iter().map(|input| input.id).collect());
        distinct(calculator.outputs().map(|output| output.id).collect());
        for input in calculator.inputs {
            if let Some(default) = input.default {
                let checked = bt_units::Quantity::new(input.kind, default.value, default.unit);
                assert!(checked.is_ok(), "{}: {checked:?}", input.id);
            }
        }
        if let OutputScale::PerUnit(scales) = &calculator.scale {
            let units: Vec<Unit> = scales.iter().map(|spec: &ScaleSpec| spec.unit).collect();
            assert_eq!(units, calculator.primary.units(), "{}", calculator.id);
        }
        for output in calculator.outputs() {
            let Method::Formula {
                recommended,
                alternatives,
                ..
            } = &output.method
            else {
                continue;
            };
            let models = || std::iter::once(recommended).chain(*alternatives);
            distinct(models().map(|model| model.id).collect());
            for model in models() {
                for validated in model.validated {
                    if let Subject::Input(id) = validated.subject {
                        assert!(output.depends_on().contains(&id), "{}: {id}", model.id);
                    }
                }
            }
        }
    }
}
