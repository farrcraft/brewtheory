//! Loading and changing the unit preferences: the core's rules, applied to the session and the store. The functions take
//! both as arguments, so tests can run them without an app.

use bt_units::{
    QuantityKind, Unit, UnitPreferences, UnitSystem, UnitsError, default_system_for_region,
};

use super::dto::PreferencesDto;
use super::locale::LocaleDto;
use super::store::PreferencesStore;
use crate::boundary::{ErrorDto, ParamsDto};
use crate::session::Session;

/// The code for a change that couldn't be stored.
pub const SAVE_FAILED: &str = "preferences.save_failed";

/// Starts the session: its number format from `locale`, and its preferences from `store`, or else the defaults of the
/// locale's region (SPEC-0001 R-20, R-21). Writes nothing.
pub fn load_preferences(
    session: &Session,
    store: &PreferencesStore,
    locale: &LocaleDto,
) -> PreferencesDto {
    let mut state = session.lock();
    let preferences = store
        .load()
        .unwrap_or_else(|| UnitPreferences::new(default_system_for_region(locale.region())));
    let dto = PreferencesDto::from(&preferences);
    state.number_format = locale.number_format();
    state.preferences = Some(preferences);
    dto
}

/// Changes the unit system and keeps the overrides.
///
/// # Errors
/// As the `set_unit_system` command.
pub fn set_unit_system(
    session: &Session,
    store: &PreferencesStore,
    system: &str,
) -> Result<PreferencesDto, ErrorDto> {
    change(session, store, |preferences| {
        preferences.set_system(UnitSystem::from_code(system)?);
        Ok(())
    })
}

/// Shows `kind` in `unit` whatever the system.
///
/// # Errors
/// As the `set_unit_override` command.
pub fn set_unit_override(
    session: &Session,
    store: &PreferencesStore,
    kind: &str,
    unit: &str,
) -> Result<PreferencesDto, ErrorDto> {
    change(session, store, |preferences| {
        preferences.set_override(QuantityKind::from_code(kind)?, Unit::from_code(unit)?)
    })
}

/// Returns `kind` to the system's default.
///
/// # Errors
/// As the `clear_unit_override` command.
pub fn clear_unit_override(
    session: &Session,
    store: &PreferencesStore,
    kind: &str,
) -> Result<PreferencesDto, ErrorDto> {
    change(session, store, |preferences| {
        preferences.clear_override(QuantityKind::from_code(kind)?);
        Ok(())
    })
}

/// Returns every kind to the system's default.
///
/// # Errors
/// As the `reset_unit_overrides` command.
pub fn reset_unit_overrides(
    session: &Session,
    store: &PreferencesStore,
) -> Result<PreferencesDto, ErrorDto> {
    change(session, store, |preferences| {
        preferences.reset_overrides();
        Ok(())
    })
}

/// Applies `edit`, stores the result, and only then puts it in effect, so the session never shows a choice that a
/// restart would lose. The lock is held throughout, because two saves must not run at once.
fn change(
    session: &Session,
    store: &PreferencesStore,
    edit: impl FnOnce(&mut UnitPreferences) -> Result<(), UnitsError>,
) -> Result<PreferencesDto, ErrorDto> {
    let mut state = session.lock();
    // Changing the defaults instead would overwrite stored preferences that were never read.
    let mut preferences = state.preferences.clone().ok_or_else(|| {
        ErrorDto::internal(&"the preferences were changed before they were loaded")
    })?;
    edit(&mut preferences).map_err(|error| ErrorDto::from_units(&error, state.number_format))?;
    store.save(&preferences).map_err(|error| {
        eprintln!("couldn't save the preferences: {error}");
        ErrorDto::new(SAVE_FAILED, ParamsDto::new())
    })?;
    let dto = PreferencesDto::from(&preferences);
    state.preferences = Some(preferences);
    Ok(dto)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use tempfile::TempDir;

    fn locale(decimal_separator: &str, language: &str) -> LocaleDto {
        LocaleDto {
            decimal_separator: decimal_separator.into(),
            language: language.into(),
        }
    }

    fn temporary_store() -> (TempDir, PreferencesStore) {
        let directory = tempfile::tempdir().expect("creates a directory");
        let store = PreferencesStore::new(directory.path().to_owned());
        (directory, store)
    }

    /// A new session on `store`, as after a restart, on a US device.
    fn start(store: &PreferencesStore) -> (Session, PreferencesDto) {
        let session = Session::default();
        let preferences = load_preferences(&session, store, &locale(".", "en-US"));
        (session, preferences)
    }

    /// The unit code of `kind`, and whether it's an override.
    fn unit<'a>(preferences: &'a PreferencesDto, kind: &str) -> (&'a str, bool) {
        let found = preferences.kinds.iter().find(|k| k.kind == kind);
        let found = found.expect("a known kind");
        (&found.unit, found.overridden)
    }

    #[test]
    fn the_first_launch_follows_the_region_and_writes_nothing() {
        // SPEC-0001 AC-25 at the boundary.
        let (directory, store) = temporary_store();
        for (language, system) in [("en-US", "us"), ("de-DE", "metric"), ("en", "metric")] {
            let session = Session::default();
            let preferences = load_preferences(&session, &store, &locale(".", language));
            assert_eq!(preferences.system, system, "{language}");
            assert!(preferences.kinds.iter().all(|kind| !kind.overridden));
        }
        let mut entries = fs::read_dir(directory.path()).expect("lists");
        assert!(entries.next().is_none());
    }

    #[test]
    fn loading_sets_the_number_format() {
        let (_directory, store) = temporary_store();
        let session = Session::default();
        load_preferences(&session, &store, &locale(",", "de-DE"));
        assert_eq!(session.number_format().decimal_separator(), ',');
    }

    #[test]
    fn kinds_follow_the_system_and_overrides_survive_it_until_reset() {
        // SPEC-0001 AC-21 and AC-22 at the boundary.
        let (_directory, store) = temporary_store();
        let (session, preferences) = start(&store);
        assert_eq!(unit(&preferences, "volume_large"), ("gal", false));
        assert_eq!(unit(&preferences, "gravity"), ("sg", false));

        set_unit_override(&session, &store, "gravity", "plato").expect("sets");
        set_unit_override(&session, &store, "color", "EBC").expect("sets");
        for (system, volume) in [("metric", "l"), ("us", "gal")] {
            let preferences = set_unit_system(&session, &store, system).expect("sets");
            assert_eq!(preferences.system, system);
            assert_eq!(unit(&preferences, "volume_large"), (volume, false));
            assert_eq!(unit(&preferences, "gravity"), ("plato", true));
            assert_eq!(unit(&preferences, "color"), ("EBC", true));
        }

        let preferences = clear_unit_override(&session, &store, "color").expect("clears");
        assert_eq!(unit(&preferences, "color"), ("SRM", false));
        assert_eq!(unit(&preferences, "gravity"), ("plato", true));
        let preferences = reset_unit_overrides(&session, &store).expect("resets");
        assert_eq!(unit(&preferences, "gravity"), ("sg", false));
    }

    #[test]
    fn a_restart_keeps_every_change() {
        // SPEC-0001 AC-26, and AC-31's command: large volumes stay in gal.
        let (_directory, store) = temporary_store();
        let (session, _) = start(&store);
        set_unit_system(&session, &store, "metric").expect("sets");
        let before = set_unit_override(&session, &store, "volume_large", "gal").expect("sets");
        drop(session);

        let (_session, after) = start(&store);
        assert_eq!(after, before);
        assert_eq!(after.system, "metric");
        assert_eq!(unit(&after, "volume_large"), ("gal", true));
        assert_eq!(unit(&after, "volume_small"), ("ml", false));
    }

    #[test]
    fn an_unusable_file_starts_with_the_defaults_and_can_be_replaced() {
        // SPEC-0001 AC-27. The store's tests cover more ways for a file to be unusable.
        for content in [
            "",
            "{",
            r#"{ "version": 99, "system": "metric", "overrides": {} }"#,
            r#"{ "version": 1, "system": "metric", "overrides": { "gravity": "xyz" } }"#,
        ] {
            let (directory, store) = temporary_store();
            fs::write(directory.path().join("preferences.json"), content).expect("writes");
            let (session, preferences) = start(&store);
            assert_eq!(preferences.system, "us", "{content}");
            assert!(preferences.kinds.iter().all(|kind| !kind.overridden));

            let changed = set_unit_override(&session, &store, "gravity", "plato").expect("sets");
            assert_eq!(start(&store).1, changed, "{content}");
        }
    }

    #[test]
    fn a_rejected_change_is_a_coded_error_and_changes_nothing() {
        let (directory, store) = temporary_store();
        let (session, before) = start(&store);
        let code = |result: Result<PreferencesDto, ErrorDto>| result.expect_err("rejected").code;
        assert_eq!(
            code(set_unit_system(&session, &store, "imperial")),
            "units.unknown_system"
        );
        assert_eq!(
            code(set_unit_override(&session, &store, "volume", "l")),
            "units.unknown_kind"
        );
        assert_eq!(
            code(set_unit_override(&session, &store, "gravity", "xyz")),
            "units.unknown_unit"
        );
        assert_eq!(
            code(set_unit_override(&session, &store, "gravity", "SRM")),
            "units.unit_not_allowed"
        );
        assert_eq!(
            code(clear_unit_override(&session, &store, "volume")),
            "units.unknown_kind"
        );
        assert!(!directory.path().join("preferences.json").exists());
        assert_eq!(start(&store).1, before);
    }

    #[test]
    fn a_change_that_cannot_be_saved_is_not_in_effect() {
        let (directory, store) = temporary_store();
        let (session, _) = start(&store);
        // A directory in the temporary file's place makes the save fail.
        let obstacle = directory.path().join("preferences.json.tmp");
        fs::create_dir(&obstacle).expect("creates");
        let error = set_unit_override(&session, &store, "gravity", "plato").expect_err("fails");
        assert_eq!(error, ErrorDto::new(SAVE_FAILED, ParamsDto::new()));

        fs::remove_dir(&obstacle).expect("removes");
        let preferences = set_unit_system(&session, &store, "metric").expect("sets");
        assert_eq!(unit(&preferences, "gravity"), ("sg", false));
    }

    #[test]
    fn a_change_before_loading_is_refused_and_keeps_the_stored_file() {
        let (_directory, store) = temporary_store();
        let (session, _) = start(&store);
        let stored = set_unit_override(&session, &store, "gravity", "plato").expect("sets");
        let error = set_unit_system(&Session::default(), &store, "metric").expect_err("refused");
        assert_eq!(error.code, ErrorDto::INTERNAL);
        assert_eq!(start(&store).1, stored);
    }
}
