//! Reference B: one input, one result with a single model, and no scale.

use bt_calc::{Calculated, PLATO_VALIDATED_MAX_SG, PLATO_VALIDATED_MIN_SG, gravity_to_plato};
use bt_units::{Gravity, Limits, QuantityKind, Unit};

use crate::calculator::{
    Calculator, ComputeError, Group, Input, Method, Model, Output, OutputScale, RawQuantity,
    Subject, Validated, Values, Variable,
};

const GRAVITY: &str = "gravity";

pub static CALCULATOR: Calculator = Calculator {
    id: "reference_b",
    name: "Reference B",
    group: Group::Development,
    description: "A test tool with one input, one model, and no scale.",
    inputs: &[Input {
        id: GRAVITY,
        label: "Gravity",
        help: None,
        kind: QuantityKind::Gravity,
        default: None,
    }],
    primary: Output {
        id: "extract",
        label: "Gravity in °P",
        kind: QuantityKind::Gravity,
        fixed_unit: Some(Unit::Plato),
        method: Method::Formula {
            inputs: &[GRAVITY],
            recommended: BUHL,
            alternatives: &[],
        },
    },
    scale: OutputScale::None {
        reason: "It tests a result without a scale.",
    },
    secondary: &[],
};

const BUHL: Model = Model {
    id: "buhl_2023",
    name: "Buhl cubic",
    formula: "E = −613.9427 + 1102.9079·SG − 622.5576·SG² + 133.5892·SG³",
    variables: &[
        Variable {
            symbol: "E",
            meaning: "Gravity in degrees Plato",
            unit: Unit::Plato,
        },
        Variable {
            symbol: "SG",
            meaning: "Specific gravity",
            unit: Unit::Sg,
        },
    ],
    source: "Buhl, J. \"Physical Equations Relating Extract and Relative Density.\" Journal of the American Society of \
        Brewing Chemists (2023), eq. 41, doi:10.1080/03610470.2023.2267947.",
    validated: &[Validated {
        subject: Subject::Input(GRAVITY),
        limits: Limits {
            min: Some(PLATO_VALIDATED_MIN_SG),
            max: Some(PLATO_VALIDATED_MAX_SG),
        },
        unit: Unit::Sg,
    }],
    compute,
};

fn compute(values: &Values) -> Result<Calculated<RawQuantity>, ComputeError> {
    let sg = values.get_in(GRAVITY, Unit::Sg)?;
    let plato = gravity_to_plato(Gravity::from_sg(sg.value)?)?;
    Ok(Calculated {
        value: RawQuantity::new(plato.value.degrees(), Unit::Plato),
        warnings: [sg.warnings, plato.warnings].concat(),
    })
}
