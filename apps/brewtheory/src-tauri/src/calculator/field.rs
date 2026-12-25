//! Reading an input field: its text, its unit, and whether it has a valid value.

use bt_calc::convert;
use bt_units::format::format_number;
use bt_units::{NumberFormat, Quantity, QuantityKind, Unit, UnitsError, parse_quantity};

use super::{Entry, EvaluateError, Input, InputRequest, RawQuantity, Settings};

/// An input field as the screen shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct FieldAnswer {
    /// The input's id.
    pub id: &'static str,
    pub kind: QuantityKind,
    /// What the field shows, without the unit: the text as typed, or the held quantity in [`Self::unit`].
    pub text: String,
    /// The unit the field is in. It differs from the one asked for when a held value can't be converted.
    pub unit: Unit,
    pub state: FieldState,
}

/// Whether a field has a value to compute with.
#[derive(Debug, Clone, PartialEq)]
pub enum FieldState {
    /// Empty (SPEC-0002 R-10).
    Missing,
    /// Not a number, or outside the physical limits, which the error states in the field's unit (SPEC-0002 R-11).
    Invalid(UnitsError),
    /// The quantity as entered. For a held value that is its own unit, not the field's.
    Valid(Quantity),
}

impl FieldAnswer {
    /// Reads `input` from the form.
    pub(super) fn read(
        input: &'static Input,
        request: Option<&InputRequest>,
        settings: &Settings<'_>,
    ) -> Result<Self, EvaluateError> {
        let requested = request.and_then(|request| request.unit);
        let unit = requested.unwrap_or_else(|| settings.preferences.unit_for(input.kind));
        require_unit(input, unit)?;
        let number_format = settings.number_format;
        match (request.map(|request| &request.entry), input.default) {
            (Some(Entry::Typed(text)), _) => Ok(Self::typed(input, text, unit)),
            (Some(Entry::Held(held)), _) => Self::held(input, *held, unit, number_format),
            (None, Some(default)) => Self::held(input, default, unit, number_format),
            (None, None) => Ok(Self::typed(input, "", unit)),
        }
    }

    /// The number in the field and its unit, to store and to send back as a held entry. It is there for a value outside
    /// the limits too, which is kept with its error (SPEC-0002 R-34).
    #[must_use]
    pub fn quantity(&self) -> Option<RawQuantity> {
        match &self.state {
            FieldState::Valid(quantity) => Some((*quantity).into()),
            FieldState::Invalid(UnitsError::OutOfRange { unit, actual, .. }) => {
                Some(RawQuantity::new(*actual, *unit))
            }
            FieldState::Invalid(_) | FieldState::Missing => None,
        }
    }

    /// Whether the field takes values below zero in its unit, so it needs a keyboard with a minus sign (SPEC-0002 R-23).
    #[must_use]
    pub fn allows_negative(&self) -> bool {
        let limits = self.kind.limits(self.unit);
        limits.is_ok_and(|limits| limits.min.is_none_or(|min| min < 0.0))
    }

    fn typed(input: &'static Input, text: &str, unit: Unit) -> Self {
        let state = if text.trim().is_empty() {
            FieldState::Missing
        } else {
            FieldState::from(parse_quantity(text, input.kind, unit))
        };
        Self {
            id: input.id,
            kind: input.kind,
            text: text.to_owned(),
            unit,
            state,
        }
    }

    /// A held value, converted to `unit` for display only. One that can't be converted, such as a value outside the
    /// limits, stays in the unit it was entered in.
    fn held(
        input: &'static Input,
        held: RawQuantity,
        unit: Unit,
        number_format: NumberFormat,
    ) -> Result<Self, EvaluateError> {
        require_unit(input, held.unit)?;
        let shown = convert(input.kind, held.value, held.unit, unit)
            .map_or(held, |converted| RawQuantity::new(converted.value, unit));
        Ok(Self {
            id: input.id,
            kind: input.kind,
            text: format_number(shown.value, shown.unit, number_format),
            unit: shown.unit,
            state: Quantity::new(input.kind, held.value, held.unit).into(),
        })
    }
}

impl From<Result<Quantity, UnitsError>> for FieldState {
    fn from(read: Result<Quantity, UnitsError>) -> Self {
        match read {
            Ok(quantity) => Self::Valid(quantity),
            Err(error) => Self::Invalid(error),
        }
    }
}

fn require_unit(input: &'static Input, unit: Unit) -> Result<(), EvaluateError> {
    if input.kind.allows(unit) {
        Ok(())
    } else {
        Err(EvaluateError::UnitNotOffered { id: input.id, unit })
    }
}
