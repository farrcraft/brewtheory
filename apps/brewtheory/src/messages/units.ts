/** The texts of the unit choices (SPEC-0001 R-16 to R-18). */
import { inSentence } from "./sentence";

/** What the brewer calls each quantity kind, by the core's code. */
const KINDS: Record<string, string> = {
  volume_large: "Batch volume",
  volume_small: "Bottle and sample volume",
  mass_large: "Grain and extract weight",
  mass_small: "Hop and sugar weight",
  temperature: "Temperature",
  temperature_difference: "Temperature change",
  time: "Time",
  volume_rate: "Boil-off rate",
  pressure: "Pressure (gauge)",
  gravity: "Gravity",
  color: "Color",
  carbonation: "Carbonation",
  percentage: "Percentage",
};

const SYSTEMS: Record<string, string> = { metric: "Metric", us: "US" };

/** The unit systems to choose from, by the core's code. */
export const UNIT_SYSTEMS = Object.entries(SYSTEMS).map(([id, label]) => ({ id, label }));

export const kindLabel = (kind: string) => KINDS[kind] ?? kind;
const systemLabel = (system: string) => SYSTEMS[system] ?? system;

/** Returns every quantity to the unit of the system. */
export const resetText = (system: string) => `Reset to ${systemLabel(system)} defaults`;

/** Returns one quantity to it. */
export const systemUnitText = (system: string) => `Use the ${systemLabel(system)} default`;

/** Which kinds don't follow the unit system, because the brewer chose their units. */
export function systemStatusText(system: string, overridden: readonly string[]): string {
  if (overridden.length === 0) return `Everything is in its usual ${systemLabel(system)} unit.`;
  return `You chose the unit for ${inSentence(overridden.map(kindLabel))}. That stays when you switch between Metric and US.`;
}

/** Where the unit of a kind comes from. */
export const kindStatusText = (overridden: boolean, system: string) =>
  overridden ? "You chose this unit." : `This is the ${systemLabel(system)} default.`;

/** Whether the unit of one field or result is the preferred one for its kind. */
export const fieldUnitStatusText = (unit: string, kind: string, isPreferred: boolean) =>
  isPreferred
    ? `${unit} is your unit for ${inSentence([kindLabel(kind)])}.`
    : `You chose ${unit} for the current calculation only.`;

export const defaultUnitText = (unit: string) => `Use ${unit} by default`;

export const PREFERENCES_FAILED_TEXT = "Couldn't load your unit preferences.";
