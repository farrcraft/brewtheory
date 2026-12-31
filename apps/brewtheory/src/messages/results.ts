import { inSentence } from "./sentence";

/** The texts in place of a result's value. No code of the core stands for them. */

/** The inputs with these labels are empty (SPEC-0002 R-10). */
export const missingText = (labels: readonly string[]) => `Enter ${inSentence(labels)}`;

/** The inputs with these labels are invalid. Each field says why. */
export const blockedText = (labels: readonly string[]) => `Check ${inSentence(labels)}`;

export const CALCULATING_TEXT = "Calculating…";

/** An error beside it says why. */
export const NO_RESULT_TEXT = "No result";
