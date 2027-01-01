import { INTERNAL_ERROR_CODE, NO_FIXTURE_CODE, type ErrorDto } from "../commands";
import { UNKNOWN_CODE_TEXT } from "./generic";
import { textParam } from "./params";

type Texts<Args extends unknown[]> = Record<string, (...args: Args) => string | null>;

/** `null` means that the parameters don't say enough, so the generic text is shown. */
export const FIELD_ERRORS: Texts<[label: string, error: ErrorDto]> = {
  "units.not_a_number": (label) => `Enter a number for ${label}`,
  "units.not_finite": (label) => `Enter a number for ${label}`,
  "units.out_of_range": (label, error) => {
    // The core formats the limits in the field's unit.
    const min = textParam(error.params, "min_display");
    const max = textParam(error.params, "max_display");
    if (min !== null && max !== null) return `${label} must be between ${min} and ${max}.`;
    if (min !== null) return `${label} must be at least ${min}.`;
    return max === null ? null : `${label} must be at most ${max}.`;
  },
};

export const RESULT_ERRORS: Texts<[]> = {
  "units.not_finite": () => "These inputs give a number that is too large to show.",
  "units.out_of_range": () => "These inputs lead to a value that isn't physically possible.",
  [INTERNAL_ERROR_CODE]: () => "Something went wrong with this result.",
};

/** The app keeps working without the save, so this says what it means instead of asking for something. */
export const INPUTS_NOT_SAVED_TEXT = "Couldn't save your inputs on this device. They will be gone after a restart.";

const SOMETHING_WENT_WRONG = "Something went wrong. Try again.";

export const COMMAND_ERRORS: Texts<[]> = {
  [INTERNAL_ERROR_CODE]: () => SOMETHING_WENT_WRONG,
  // Mistakes in our own code. Nothing the brewer does can cause or fix them.
  "units.unknown_unit": () => SOMETHING_WENT_WRONG,
  "units.unknown_kind": () => SOMETHING_WENT_WRONG,
  "units.unknown_system": () => SOMETHING_WENT_WRONG,
  "units.unit_not_allowed": () => SOMETHING_WENT_WRONG,
  "calculators.unknown_calculator": () => "BrewTheory doesn't have this calculator.",
  "calculators.save_failed": () => "Couldn't save this on your device.",
  "preferences.save_failed": () => "Couldn't save your units on this device, so they haven't changed.",
  [NO_FIXTURE_CODE]: () => "The mock commands have no answer for this input.",
};

/** Why a field has no valid value. `label` is the field's label, which the text names (SPEC-0001 R-10). */
export function fieldErrorText(error: ErrorDto, label: string): string {
  return FIELD_ERRORS[error.code]?.(label, error) ?? UNKNOWN_CODE_TEXT;
}

/** Why there is no result although every input is valid. */
export function resultErrorText(error: ErrorDto): string {
  return RESULT_ERRORS[error.code]?.() ?? UNKNOWN_CODE_TEXT;
}

/** Why a command failed as a whole. */
export function commandErrorText(error: ErrorDto): string {
  return COMMAND_ERRORS[error.code]?.() ?? SOMETHING_WENT_WRONG;
}
