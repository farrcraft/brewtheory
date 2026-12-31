/**
 * The English texts for the codes that the core returns (ADR-0003 Decision 3, SPEC-0002 R-16). `fixtures/codes.json`,
 * which `just fixtures` generates, lists every code, and `messages.test.ts` requires a text for each.
 */
export { EXACT_CONVERSION_TEXT, modelStatusText, NO_RANGE_TEXT, rangeText } from "./detail";
export { commandErrorText, fieldErrorText, INPUTS_NOT_SAVED_TEXT, resultErrorText } from "./errors";
export { noteText } from "./notes";
export { blockedText, CALCULATING_TEXT, missingText, NO_RESULT_TEXT } from "./results";
export {
  fieldUnitStatusText,
  kindLabel,
  kindStatusText,
  PREFERENCES_FAILED_TEXT,
  resetText,
  systemStatusText,
  systemUnitText,
  UNIT_SYSTEMS,
  defaultUnitText,
} from "./units";
export { warningText } from "./warnings";
