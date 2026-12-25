//! Reference A: two inputs, a primary result with two models and a scale, and a unit conversion as a secondary result.

use bt_calc::{
    CalcWarning, Calculated, PLATO_VALIDATED_MAX_SG, PLATO_VALIDATED_MIN_SG, ScaleSpec,
    plato_validated_range,
};
use bt_units::{Limits, QuantityKind, Unit, ValidatedRange};

use crate::calculator::{
    Calculator, ComputeError, Group, Input, Method, Model, Output, OutputScale, RawQuantity,
    Subject, Validated, Values, Variable,
};

const VOLUME: &str = "volume";
const GRAVITY: &str = "gravity";

pub static CALCULATOR: Calculator = Calculator {
    id: "reference_a",
    name: "Reference A",
    group: Group::Development,
    description: "A test tool with two inputs, two models, and a scale.",
    inputs: &[
        Input {
            id: VOLUME,
            label: "Volume",
            help: Some("Any volume. It starts at 20 litres."),
            kind: QuantityKind::VolumeLarge,
            default: Some(RawQuantity::new(20.0, Unit::Liter)),
        },
        Input {
            id: GRAVITY,
            label: "Gravity",
            help: None,
            kind: QuantityKind::Gravity,
            default: None,
        },
    ],
    primary: Output {
        id: "temperature",
        label: "Test temperature",
        kind: QuantityKind::Temperature,
        fixed_unit: None,
        method: Method::Formula {
            inputs: &[VOLUME, GRAVITY],
            recommended: STEEP,
            alternatives: &[GENTLE],
        },
    },
    scale: OutputScale::PerUnit(&[
        ScaleSpec {
            unit: Unit::Celsius,
            min: 0.0,
            max: 100.0,
            step: 20.0,
            subdivisions: 4,
            decimals: 0,
        },
        ScaleSpec {
            unit: Unit::Fahrenheit,
            min: 30.0,
            max: 210.0,
            step: 30.0,
            subdivisions: 3,
            decimals: 0,
        },
    ]),
    secondary: &[Output {
        id: "extract",
        label: "Gravity in °P",
        kind: QuantityKind::Gravity,
        fixed_unit: Some(Unit::Plato),
        method: Method::Conversion { input: GRAVITY },
    }],
};

const SOURCE: &str = "Made up for testing BrewTheory. It isn't a brewing formula.";

const VARIABLES: &[Variable] = &[
    Variable {
        symbol: "T",
        meaning: "Test temperature",
        unit: Unit::Celsius,
    },
    Variable {
        symbol: "V",
        meaning: "Volume",
        unit: Unit::Liter,
    },
    Variable {
        symbol: "SG",
        meaning: "Specific gravity",
        unit: Unit::Sg,
    },
];

const VALIDATED_GRAVITY: Validated = Validated {
    subject: Subject::Input(GRAVITY),
    limits: Limits {
        min: Some(PLATO_VALIDATED_MIN_SG),
        max: Some(PLATO_VALIDATED_MAX_SG),
    },
    unit: Unit::Sg,
};

/// Limits only an input, so its scale has no untested region.
const STEEP: Model = Model {
    id: "steep",
    name: "Steep test model",
    formula: "T = V + 1000 × (SG − 1)",
    variables: VARIABLES,
    source: SOURCE,
    validated: &[VALIDATED_GRAVITY],
    compute: |values| temperature(values, 1000.0),
};

/// Limits the result as well, so its scale has untested regions on both sides.
const GENTLE: Model = Model {
    id: "gentle",
    name: "Gentle test model",
    formula: "T = V + 500 × (SG − 1)",
    variables: VARIABLES,
    source: SOURCE,
    validated: &[
        VALIDATED_GRAVITY,
        Validated {
            subject: Subject::Output,
            limits: Limits {
                min: Some(GENTLE_RANGE.min),
                max: Some(GENTLE_RANGE.max),
            },
            unit: GENTLE_RANGE.unit,
        },
    ],
    compute: |values| {
        let result = temperature(values, 500.0)?;
        let check = GENTLE_RANGE.check(result.value.value);
        Ok(result.with_warning(CalcWarning::from_range_check(check)))
    },
};

const GENTLE_RANGE: ValidatedRange = ValidatedRange::new(20.0, 60.0, Unit::Celsius);

/// The volume in litres plus `slope` for each 1.000 SG above water, as °C.
fn temperature(values: &Values, slope: f64) -> Result<Calculated<RawQuantity>, ComputeError> {
    let volume = values.get_in(VOLUME, Unit::Liter)?;
    let sg = values.get_in(GRAVITY, Unit::Sg)?;
    let celsius = volume.value + slope * (sg.value - 1.0);
    let check = plato_validated_range().check(sg.value);
    Ok(Calculated {
        value: RawQuantity::new(celsius, Unit::Celsius),
        warnings: [volume.warnings, sg.warnings].concat(),
    }
    .with_warning(CalcWarning::from_range_check(check)))
}
