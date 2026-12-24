import type { KindPreferenceDto, LocaleDto, PreferencesDto, UnitOptionDto } from "../../bindings/commands";
import type { CommandResult } from "../result";

/** The device's locale, as `load_preferences` takes it. */
export type Locale = LocaleDto;

/** The unit preferences in effect, as every preferences command returns them. */
export type Preferences = PreferencesDto;

/** The unit one quantity kind is shown in. */
export type KindPreference = KindPreferenceDto;

/** A unit to choose. */
export type UnitOption = UnitOptionDto;

/**
 * The preferences commands. Each one answers with all the preferences now in effect. Systems, kinds, and units are the
 * core's stable codes. These methods never reject: failures come back as errors, and leave the preferences unchanged.
 */
export interface PreferencesClient {
  /** Starts the session. Call it before any other command that formats a number or reads a preference. */
  loadPreferences(locale: Locale): Promise<CommandResult<Preferences>>;
  /** Changes the unit system and keeps the overrides. */
  setUnitSystem(system: string): Promise<CommandResult<Preferences>>;
  /** Shows every quantity of a `kind` in `unit`, whatever the system. */
  setUnitOverride(kind: string, unit: string): Promise<CommandResult<Preferences>>;
  /** Returns a `kind` to the system's default unit. */
  clearUnitOverride(kind: string): Promise<CommandResult<Preferences>>;
  /** Returns every kind to the system's default unit. */
  resetUnitOverrides(): Promise<CommandResult<Preferences>>;
}
