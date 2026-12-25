//! The result scale: where a primary result falls on a graduated track (SPEC-0002 R-36 to R-43).
//!
//! A [`ScaleSpec`] is the fixed part, which a calculator defines for each unit of its result.
//! [`ScaleSpec::scale`] adds the result and the model's validated range, and returns a [`Scale`] that
//! the UI draws without any arithmetic. Positions are percentages of the track's length, linear in
//! the scale's unit, from 0 at its low end to 100 at its high end.

use bt_units::format::{format_decimals, precision};
use bt_units::{Limits, NumberFormat, QuantityKind, Unit, UnitsError, parse_number};

use crate::{CalcError, convert};

/// The most numbered steps a scale can have. Far more than fit on a phone; it only keeps a mistyped
/// step from producing millions of graduations.
const MAX_STEPS: u32 = 50;

/// How far a value may be from a graduation or an end and still count as on it, as a share of the
/// step or of the track.
///
/// # Source
/// Our own choice, not from a publication: it absorbs the rounding of unit conversions, so that
/// 212 °F is at 100 °C and not beyond it.
///
/// # Validity
/// Far above the error of a conversion (1 part in 10⁹, SPEC-0001 R-7), and far below a pixel.
const TOLERANCE: f64 = 1e-6;

/// A scale's definition for one unit: a display choice, not a physical limit or a validated range.
/// It doesn't depend on the inputs or the model, so results can be compared by the marker's position
/// (SPEC-0002 R-38).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScaleSpec {
    /// The unit the result is shown in. The other values are in this unit.
    pub unit: Unit,
    /// The low end.
    pub min: f64,
    /// The high end: a whole number of steps above the low end.
    pub max: f64,
    /// The distance between two numbers.
    pub step: f64,
    /// How many parts minor graduations divide each step into. 1 means no minor graduations.
    pub subdivisions: u8,
    /// The decimal places of the numbers: enough to write each one exactly, and at most the unit's
    /// display precision.
    pub decimals: usize,
}

/// A scale to draw (SPEC-0002 R-37).
#[derive(Debug, Clone, PartialEq)]
pub struct Scale {
    /// The graduations from low to high. The first and the last are the ends, and have numbers.
    pub graduations: Vec<Graduation>,
    /// The result's place, or `None` while it has no value (SPEC-0002 R-41).
    pub marker: Option<Marker>,
    /// The parts outside the model's validated range, from low to high (SPEC-0002 R-40).
    pub untested: Vec<UntestedRegion>,
}

/// One line on the track.
#[derive(Debug, Clone, PartialEq)]
pub struct Graduation {
    /// Its position in percent.
    pub position: f64,
    /// Its number in the locale's format, without the unit. `None` for a minor graduation.
    pub label: Option<String>,
}

/// Where the result is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Marker {
    /// Its position in percent. A value beyond an end is at that end.
    pub position: f64,
    /// Whether the value is on the scale.
    pub place: MarkerPlace,
}

/// Whether a value is on its scale. One beyond an end is drawn differently from one exactly at it
/// (SPEC-0002 R-39).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkerPlace {
    /// On the scale, its ends included.
    Within,
    /// Below the low end.
    Below,
    /// Above the high end.
    Above,
}

/// A part of the track outside the validated range.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UntestedRegion {
    /// Where it starts, in percent.
    pub start: f64,
    /// Where it ends, in percent. Always greater than the start.
    pub end: f64,
}

impl ScaleSpec {
    /// The scale for a result of `kind`.
    ///
    /// - `value` is the unrounded result in [`Self::unit`], or `None` while there isn't one.
    /// - `validity` is the model's validated range **on the result's own quantity**, in any unit of
    ///   `kind`. Pass `None` if the model limits only other inputs, which have no place on this scale
    ///   (SPEC-0002 R-40).
    ///
    /// # Errors
    /// - [`CalcError::InvalidScale`] if the definition breaks a rule in the fields' documentation.
    /// - [`CalcError::Units`] if `value` isn't finite, the scale's unit isn't one of the kind's, or
    ///   `validity` isn't a valid quantity of the kind.
    pub fn scale(
        &self,
        kind: QuantityKind,
        value: Option<f64>,
        validity: Option<(Limits, Unit)>,
        number_format: NumberFormat,
    ) -> Result<Scale, CalcError> {
        let unit = self.unit;
        if !kind.allows(unit) {
            return Err(UnitsError::UnitNotAllowed { kind, unit }.into());
        }
        Ok(Scale {
            graduations: self.graduations(number_format)?,
            marker: value.map(|value| self.marker(value)).transpose()?,
            untested: match validity {
                Some((limits, from)) => self.untested(kind, limits, from)?,
                None => Vec::new(),
            },
        })
    }

    /// How many steps there are between the ends, once the definition is checked.
    fn steps(&self) -> Result<u32, CalcError> {
        let ordered = self.min.is_finite() && self.max.is_finite() && self.min < self.max;
        if !ordered {
            return Err(self.invalid("its ends aren't two finite numbers in order"));
        }
        if self.subdivisions == 0 {
            return Err(self.invalid("a step has no parts"));
        }
        if self.decimals > precision(self.unit) {
            return Err(self.invalid("its numbers have more decimals than the result"));
        }
        (1..=MAX_STEPS)
            .find(|&steps| {
                (f64::from(steps) * self.step - (self.max - self.min)).abs()
                    <= TOLERANCE * self.step
            })
            .ok_or_else(|| self.invalid("its ends aren't 1 to 50 whole steps apart"))
    }

    fn graduations(&self, number_format: NumberFormat) -> Result<Vec<Graduation>, CalcError> {
        let steps = self.steps()?;
        let subdivisions = u32::from(self.subdivisions);
        let parts = steps * subdivisions;
        (0..=parts)
            .map(|part| {
                let label = if part % subdivisions == 0 {
                    Some(self.label(part / subdivisions, number_format)?)
                } else {
                    None
                };
                Ok(Graduation {
                    position: 100.0 * f64::from(part) / f64::from(parts),
                    label,
                })
            })
            .collect()
    }

    /// The number `step` steps above the low end. It must be exact: a rounded number would be in the
    /// wrong place.
    fn label(&self, step: u32, number_format: NumberFormat) -> Result<String, CalcError> {
        let number = self.min + f64::from(step) * self.step;
        let label = format_decimals(number, self.decimals, number_format);
        let shown = parse_number(&label, self.unit)?;
        if (shown - number).abs() <= TOLERANCE * self.step {
            Ok(label)
        } else {
            Err(self.invalid("its numbers need more decimals"))
        }
    }

    fn marker(&self, value: f64) -> Result<Marker, CalcError> {
        if !value.is_finite() {
            return Err(UnitsError::NotFinite { unit: self.unit }.into());
        }
        let slack = TOLERANCE * (self.max - self.min);
        let place = if value < self.min - slack {
            MarkerPlace::Below
        } else if value > self.max + slack {
            MarkerPlace::Above
        } else {
            MarkerPlace::Within
        };
        Ok(Marker {
            position: self.position(value),
            place,
        })
    }

    /// The parts of the track outside `limits`, which are in `from`. A sliver that only rounding
    /// explains is left out.
    fn untested(
        &self,
        kind: QuantityKind,
        limits: Limits,
        from: Unit,
    ) -> Result<Vec<UntestedRegion>, CalcError> {
        let position = |limit: Option<f64>, open: f64| match limit {
            Some(limit) => {
                convert(kind, limit, from, self.unit).map(|bound| self.position(bound.value))
            }
            None => Ok(open),
        };
        let below = UntestedRegion {
            start: 0.0,
            end: position(limits.min, 0.0)?,
        };
        let above = UntestedRegion {
            start: position(limits.max, 100.0)?,
            end: 100.0,
        };
        Ok([below, above]
            .into_iter()
            .filter(|region| region.end - region.start > 100.0 * TOLERANCE)
            .collect())
    }

    /// The position of `value` in percent, held between the ends.
    fn position(&self, value: f64) -> f64 {
        (100.0 * (value - self.min) / (self.max - self.min)).clamp(0.0, 100.0)
    }

    const fn invalid(&self, reason: &'static str) -> CalcError {
        CalcError::InvalidScale {
            unit: self.unit,
            reason,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;
    use bt_units::Gravity;
    use proptest::prelude::*;

    use crate::conversion_info;

    const SG: ScaleSpec = ScaleSpec {
        unit: Unit::Sg,
        min: 1.0,
        max: 1.16,
        step: 0.04,
        subdivisions: 4,
        decimals: 2,
    };

    const PLATO: ScaleSpec = ScaleSpec {
        unit: Unit::Plato,
        min: 0.0,
        max: 40.0,
        step: 10.0,
        subdivisions: 5,
        decimals: 0,
    };

    const CELSIUS: ScaleSpec = ScaleSpec {
        unit: Unit::Celsius,
        min: 0.0,
        max: 100.0,
        step: 20.0,
        subdivisions: 1,
        decimals: 0,
    };

    fn labels(scale: &Scale) -> Vec<&str> {
        let labels = scale.graduations.iter();
        labels.filter_map(|g| g.label.as_deref()).collect()
    }

    fn at(spec: ScaleSpec, kind: QuantityKind, value: f64) -> Marker {
        let scale = spec.scale(kind, Some(value), None, NumberFormat::default());
        scale.unwrap().marker.unwrap()
    }

    fn gravity_validity() -> Option<(Limits, Unit)> {
        let info = conversion_info(QuantityKind::Gravity, Unit::Sg, Unit::Plato);
        let info = info.unwrap().unwrap();
        Some((info.validity, info.validity_unit))
    }

    fn untested(spec: ScaleSpec, kind: QuantityKind, limits: Limits, unit: Unit) -> Vec<[f64; 2]> {
        let scale = spec.scale(kind, None, Some((limits, unit)), NumberFormat::default());
        let regions = scale.unwrap().untested.into_iter();
        regions.map(|r| [r.start, r.end]).collect()
    }

    #[test]
    fn numbers_and_minor_graduations_are_evenly_spaced_with_a_number_at_each_end() {
        let scale = SG
            .scale(QuantityKind::Gravity, None, None, NumberFormat::default())
            .unwrap();
        assert_eq!(labels(&scale), ["1.00", "1.04", "1.08", "1.12", "1.16"]);
        assert_eq!(scale.graduations.len(), 17);
        for (i, graduation) in (0_u32..).zip(&scale.graduations) {
            assert_abs_diff_eq!(graduation.position, f64::from(i) * 6.25, epsilon = 1e-9);
            assert_eq!(graduation.label.is_some(), i % 4 == 0, "{i}");
        }
    }

    #[test]
    fn numbers_use_the_locale_separator() {
        // SPEC-0002 R-37, SPEC-0001 R-23.
        let comma = NumberFormat::from_decimal_separator(",");
        let scale = SG.scale(QuantityKind::Gravity, None, None, comma).unwrap();
        assert_eq!(labels(&scale), ["1,00", "1,04", "1,08", "1,12", "1,16"]);
    }

    #[test]
    fn a_scale_can_start_below_zero() {
        let spec = ScaleSpec {
            min: -20.0,
            max: 20.0,
            ..CELSIUS
        };
        let scale = spec
            .scale(
                QuantityKind::Temperature,
                Some(-10.0),
                None,
                NumberFormat::default(),
            )
            .unwrap();
        assert_eq!(labels(&scale), ["-20", "0", "20"]);
        assert_abs_diff_eq!(scale.marker.unwrap().position, 25.0, epsilon = 1e-9);
    }

    #[test]
    fn the_marker_moves_and_the_graduations_stay() {
        // SPEC-0002 AC-36: neither the value nor the model's range changes the graduations.
        let scale = |value, validity| {
            SG.scale(
                QuantityKind::Gravity,
                value,
                validity,
                NumberFormat::default(),
            )
            .unwrap()
        };
        let low = scale(Some(1.04), None);
        let high = scale(Some(1.12), gravity_validity());
        let empty = scale(None, None);
        assert_abs_diff_eq!(low.marker.unwrap().position, 25.0, epsilon = 1e-9);
        assert_abs_diff_eq!(high.marker.unwrap().position, 75.0, epsilon = 1e-9);
        // R-41: no value, no marker.
        assert_eq!(empty.marker, None);
        assert_eq!(low.graduations, high.graduations);
        assert_eq!(low.graduations, empty.graduations);
    }

    #[test]
    fn a_value_beyond_an_end_is_told_apart_from_one_at_the_end() {
        // SPEC-0002 AC-38.
        let cases = [
            (0.999, 0.0, MarkerPlace::Below),
            (1.0, 0.0, MarkerPlace::Within),
            (1.16, 100.0, MarkerPlace::Within),
            (1.161, 100.0, MarkerPlace::Above),
        ];
        for (value, position, place) in cases {
            let marker = at(SG, QuantityKind::Gravity, value);
            assert_abs_diff_eq!(marker.position, position, epsilon = 1e-9);
            assert_eq!(marker.place, place, "{value}");
        }
    }

    #[test]
    fn a_rounding_error_does_not_put_a_value_beyond_the_end() {
        let kind = QuantityKind::Temperature;
        for (fahrenheit, position) in [(32.0, 0.0), (212.0, 100.0)] {
            let celsius = convert(kind, fahrenheit, Unit::Fahrenheit, Unit::Celsius).unwrap();
            for error in [-1e-9, 0.0, 1e-9] {
                let marker = at(CELSIUS, kind, celsius.value + error);
                assert_eq!(marker.place, MarkerPlace::Within);
                assert_abs_diff_eq!(marker.position, position, epsilon = 1e-6);
            }
        }
    }

    #[test]
    fn the_part_outside_the_validated_range_is_untested() {
        // SPEC-0002 AC-39.
        let kind = QuantityKind::Temperature;
        let limits = |min, max| Limits { min, max };
        let of = |limits| untested(CELSIUS, kind, limits, Unit::Celsius);
        assert_eq!(
            of(limits(Some(10.0), Some(75.0))),
            [[0.0, 10.0], [75.0, 100.0]]
        );
        assert_eq!(of(limits(None, Some(75.0))), [[75.0, 100.0]]);
        assert_eq!(of(limits(Some(10.0), None)), [[0.0, 10.0]]);
        // The range covers the whole scale, or none of it.
        assert!(of(limits(Some(-5.0), Some(120.0))).is_empty());
        assert!(of(limits(Some(0.0), Some(100.0))).is_empty());
        assert!(of(limits(None, None)).is_empty());
        assert_eq!(of(limits(Some(150.0), Some(200.0))), [[0.0, 100.0]]);
    }

    #[test]
    fn a_validated_range_in_another_unit_is_converted() {
        // SPEC-0002 R-40: a conversion's input range is on the result's own quantity.
        let limits = Limits {
            min: Some(32.0),
            max: Some(167.0),
        };
        let regions = untested(CELSIUS, QuantityKind::Temperature, limits, Unit::Fahrenheit);
        // 32 °F is the low end, so no sliver is left there.
        assert_eq!(regions.len(), 1);
        assert_abs_diff_eq!(regions[0][0], 75.0, epsilon = 1e-6);

        // Buhl's cubic is validated to 1.12913 SG, which is 30 °P.
        let (limits, unit) = gravity_validity().unwrap();
        let regions = untested(PLATO, QuantityKind::Gravity, limits, unit);
        let last = regions.last().unwrap();
        assert_abs_diff_eq!(last[0], 75.0, epsilon = 0.1);
        assert_abs_diff_eq!(last[1], 100.0);
    }

    #[test]
    fn a_wrong_definition_is_rejected() {
        let wrong = [
            ScaleSpec {
                max: 0.0,
                ..CELSIUS
            },
            ScaleSpec {
                max: f64::INFINITY,
                ..CELSIUS
            },
            ScaleSpec {
                min: f64::NAN,
                ..CELSIUS
            },
            ScaleSpec {
                step: 30.0,
                ..CELSIUS
            },
            ScaleSpec {
                step: 0.0,
                ..CELSIUS
            },
            ScaleSpec {
                step: -20.0,
                ..CELSIUS
            },
            ScaleSpec {
                step: f64::NAN,
                ..CELSIUS
            },
            ScaleSpec {
                step: 1.0,
                ..CELSIUS
            },
            ScaleSpec {
                subdivisions: 0,
                ..CELSIUS
            },
            ScaleSpec {
                decimals: 2,
                ..CELSIUS
            },
            ScaleSpec {
                step: 12.5,
                ..CELSIUS
            },
        ];
        for spec in wrong {
            let kind = QuantityKind::Temperature;
            let error = spec
                .scale(kind, None, None, NumberFormat::default())
                .unwrap_err();
            assert_eq!(error.code(), "calc.invalid_scale", "{spec:?}");
        }
    }

    #[test]
    fn invalid_values_and_units_keep_their_codes() {
        let nan = CELSIUS.scale(
            QuantityKind::Temperature,
            Some(f64::NAN),
            None,
            NumberFormat::default(),
        );
        assert_eq!(nan.unwrap_err().code(), "units.not_finite");
        let kind = CELSIUS.scale(QuantityKind::Gravity, None, None, NumberFormat::default());
        assert_eq!(kind.unwrap_err().code(), "units.unit_not_allowed");
    }

    proptest! {
        /// Every position is on the track, wherever the value is.
        #[test]
        fn positions_stay_on_the_track(
            value in -1.0e6..1.0e6_f64,
            min in proptest::option::of(-273.0..500.0_f64),
            width in proptest::option::of(0.0..500.0_f64),
        ) {
            let max = width.map(|width| min.unwrap_or(0.0) + width);
            let validity = Some((Limits { min, max }, Unit::Celsius));
            let scale = CELSIUS
                .scale(QuantityKind::Temperature, Some(value), validity, NumberFormat::default())
                .unwrap();
            let on_track = |position: f64| (0.0..=100.0).contains(&position);
            prop_assert!(on_track(scale.marker.unwrap().position));
            let mut previous_end = 0.0;
            for region in &scale.untested {
                prop_assert!(on_track(region.start) && on_track(region.end));
                prop_assert!(previous_end <= region.start && region.start < region.end);
                previous_end = region.end;
            }
        }

        /// A higher value is never to the left of a lower one, and on the scale it is to the right.
        #[test]
        fn positions_keep_the_order_of_values(
            a in Gravity::MIN_SG..=Gravity::MAX_SG,
            b in Gravity::MIN_SG..=Gravity::MAX_SG,
        ) {
            prop_assume!((a - b).abs() > 1e-9);
            let (low, high) = if a < b { (a, b) } else { (b, a) };
            let left = at(SG, QuantityKind::Gravity, low);
            let right = at(SG, QuantityKind::Gravity, high);
            prop_assert!(left.position <= right.position);
            if SG.min <= low && high <= SG.max {
                prop_assert!(left.position < right.position);
            }
        }
    }
}
