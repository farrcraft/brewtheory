import type { Calculator, WarningDto } from "../commands";
import { UNKNOWN_CODE_TEXT } from "./generic";
import { textParam } from "./params";

/** The inputs and results that a warning can be about. */
type Labels = Pick<Calculator, "inputs" | "outputs">;

const WARNINGS: Record<string, (warning: WarningDto, labels: Labels) => string | null> = {
  "calc.outside_validated_range": (warning, labels) => {
    const min = textParam(warning.params, "min_display");
    const max = textParam(warning.params, "max_display");
    if (min === null || max === null) return null;
    const subject = subjectLabel(warning, labels) ?? "A value";
    return `${subject} is outside ${min} to ${max}, the range this model was tested on.`;
  },
};

/** Why a result needs care. `calculator` has the labels of what the warning is about. */
export function warningText(warning: WarningDto, calculator: Labels): string {
  return WARNINGS[warning.code]?.(warning, calculator) ?? UNKNOWN_CODE_TEXT;
}

/** The label of the input or result that the warning is about. An input and a result can have the same id. */
function subjectLabel({ params }: WarningDto, { inputs, outputs }: Labels): string | null {
  const input = textParam(params, "input");
  const output = textParam(params, "output");
  const subject = inputs.find(({ id }) => id === input) ?? outputs.find(({ id }) => id === output);
  return subject?.label ?? null;
}
