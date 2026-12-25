//! The DTOs that only the preferences commands use.

use bt_units::{QuantityKind, UnitPreferences};
use serde::Serialize;
use specta::Type;

use crate::boundary::UnitDto;

/// The unit preferences in effect.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct PreferencesDto {
    /// The unit system's code, `"metric"` or `"us"`.
    pub system: String,
    /// Every quantity kind, in the core's order.
    pub kinds: Vec<KindPreferenceDto>,
}

/// The unit one quantity kind is shown in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct KindPreferenceDto {
    /// The kind's code, such as `"volume_large"`.
    pub kind: String,
    /// The code of the unit in effect: the override, or else the system's default.
    pub unit: String,
    /// Whether the brewer chose the unit, so a change of system keeps it.
    pub overridden: bool,
    /// The units the kind can be shown in.
    pub units: Vec<UnitDto>,
}

impl From<&UnitPreferences> for PreferencesDto {
    fn from(preferences: &UnitPreferences) -> Self {
        Self {
            system: preferences.system().code().to_owned(),
            kinds: QuantityKind::ALL
                .into_iter()
                .map(|kind| KindPreferenceDto {
                    kind: kind.code().to_owned(),
                    unit: preferences.unit_for(kind).code().to_owned(),
                    overridden: preferences.override_for(kind).is_some(),
                    units: kind.units().iter().copied().map(Into::into).collect(),
                })
                .collect(),
        }
    }
}
