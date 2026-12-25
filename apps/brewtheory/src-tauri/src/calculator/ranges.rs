//! Validated ranges as the screen states them: naming what they limit, in the unit it is shown in (SPEC-0002 R-12, R-13,
//! R-16). A model states its ranges in its own unit, which may not be on the screen.

use bt_calc::{CalcWarning, convert};
use bt_units::{Limits, QuantityKind, Unit, ValidatedRange};

use super::{FieldAnswer, Output, Subject, Validated};

/// A warning about a result, as the screen states it.
#[derive(Debug, Clone, PartialEq)]
pub struct OutputWarning {
    /// The warning, with its range in the unit of the field or result it is about.
    pub warning: CalcWarning,
    /// What the warning is about, if it is about one value on the screen.
    pub subject: Option<Subject>,
}

/// A result and the fields around it, as they are shown.
#[derive(Debug, Clone, Copy)]
pub(super) struct Screen<'a> {
    pub fields: &'a [FieldAnswer],
    pub output: &'static Output,
    /// The unit the result is shown in.
    pub unit: Unit,
}

impl Screen<'_> {
    /// `validated` in the unit its subject is shown in, or unchanged if it has no equivalent there.
    pub fn range(&self, validated: Validated) -> Validated {
        let Validated {
            subject,
            limits,
            unit,
        } = validated;
        let restated = || {
            let (kind, to) = self.shown_as(subject)?;
            let bound = |bound: Option<f64>| match bound {
                Some(bound) => in_unit(kind, bound, unit, to).map(Some),
                None => Some(None),
            };
            Some(Validated {
                subject,
                limits: Limits {
                    min: bound(limits.min)?,
                    max: bound(limits.max)?,
                },
                unit: to,
            })
        };
        restated().unwrap_or(validated)
    }

    /// `warning` about a result of `value`, whose model or conversion states the `stated` ranges.
    pub fn warning(&self, warning: CalcWarning, value: f64, stated: &[Validated]) -> OutputWarning {
        let CalcWarning::OutsideValidatedRange { range, actual } = &warning else {
            return OutputWarning {
                warning,
                subject: None,
            };
        };
        let subject = self.subject(*range, *actual, value, stated);
        let restated = subject.and_then(|subject| {
            let (kind, to) = self.shown_as(subject)?;
            let shown = |value| in_unit(kind, value, range.unit, to);
            Some(CalcWarning::OutsideValidatedRange {
                range: ValidatedRange::new(shown(range.min)?, shown(range.max)?, to),
                actual: shown(*actual)?,
            })
        });
        OutputWarning {
            warning: restated.unwrap_or(warning),
            subject,
        }
    }

    /// The value that `actual` is. The model states most ranges, and what they limit. A range that it doesn't state comes
    /// from converting a value on the screen.
    fn subject(
        &self,
        range: ValidatedRange,
        actual: f64,
        value: f64,
        stated: &[Validated],
    ) -> Option<Subject> {
        let is_actual = |subject: &Subject| {
            self.value_in(*subject, value, range.unit)
                .is_some_and(|value| (value - actual).abs() <= 1e-6 * actual.abs().max(1.0))
        };
        let limits = Limits {
            min: Some(range.min),
            max: Some(range.max),
        };
        let inputs = self.output.depends_on().iter().copied();
        stated
            .iter()
            .filter(|validated| validated.unit == range.unit && validated.limits == limits)
            .map(|validated| validated.subject)
            .chain(inputs.map(Subject::Input))
            .chain([Subject::Output])
            .find(is_actual)
    }

    /// The value of `subject` in `unit`, where the result is `value`.
    fn value_in(&self, subject: Subject, value: f64, unit: Unit) -> Option<f64> {
        match subject {
            Subject::Input(id) => {
                let field = self.field(id)?;
                let entered = field.quantity()?;
                in_unit(field.kind, entered.value, entered.unit, unit)
            }
            Subject::Output => in_unit(self.output.kind, value, self.unit, unit),
        }
    }

    /// The kind and the unit that `subject` is shown in.
    fn shown_as(&self, subject: Subject) -> Option<(QuantityKind, Unit)> {
        match subject {
            Subject::Input(id) => self.field(id).map(|field| (field.kind, field.unit)),
            Subject::Output => Some((self.output.kind, self.unit)),
        }
    }

    fn field(&self, id: &str) -> Option<&FieldAnswer> {
        self.fields.iter().find(|field| field.id == id)
    }
}

/// `value` in the unit `to`. The conversion's own warnings don't matter here.
fn in_unit(kind: QuantityKind, value: f64, from: Unit, to: Unit) -> Option<f64> {
    if from == to {
        return Some(value);
    }
    convert(kind, value, from, to)
        .ok()
        .map(|converted| converted.value)
}
