/** The texts of a formula detail (SPEC-0002 R-13, R-19). */

/** A validated range, from the bounds that the core has formatted. A `null` bound is no limit on that side. */
export function rangeText(min: string | null, max: string | null): string {
  if (min !== null && max !== null) return `${min} to ${max}`;
  if (min !== null) return `${min} or more`;
  return max === null ? "any value" : `${max} or less`;
}

/** Shown in place of the source, because an exact conversion has none. */
export const EXACT_CONVERSION_TEXT = "This is an exact conversion between units, so it needs no model.";

/** Shown in place of the ranges. */
export const NO_RANGE_TEXT = "Its source gives no limits.";

/** Why this model is in use. `brewersDefault` is the name of the brewer's own default, if they have one. */
export function modelStatusText(name: string, isRecommended: boolean, brewersDefault: string | null): string {
  if (name === brewersDefault) return "This is your default model.";
  const theirs = brewersDefault === null ? "" : ` Your default is ${brewersDefault}.`;
  return isRecommended
    ? `This is the recommended model.${theirs}`
    : `You chose this model for the current calculation only.${theirs}`;
}
