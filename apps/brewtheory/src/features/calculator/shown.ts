import type {
  Calculator,
  EvaluatedResult,
  Evaluation,
  LatestAnswer,
  ResultModel,
  ResultScale,
  UnitOption,
} from "../../commands";
import {
  blockedText,
  CALCULATING_TEXT,
  missingText,
  NO_RESULT_TEXT,
  resultErrorText,
  warningText,
} from "../../messages";

/** What a result shows: its value, or a text in place of it. */
export type Shown =
  { kind: "value"; number: string; unit: string; warnings: string[] } | { kind: "text"; text: string; error?: string };

/** A result, ready to show. */
export interface ShownResult {
  id: string;
  label: string;
  /** The code of its quantity kind. */
  kind: string;
  /** The unit it is in, which it has without a value too. */
  unit: UnitOption | null;
  /** The units to choose from. */
  units: readonly UnitOption[];
  /** The model it uses, whose name is always beside it (SPEC-0002 R-18). An exact conversion has none. */
  model: ResultModel | null;
  shown: Shown;
  /** Its scale, which stays in place without a value but then has no marker (SPEC-0002 R-41). Only a primary result has one. */
  scale: ResultScale | null;
}

function showOutcome({ outcome, unit }: EvaluatedResult, calculator: Calculator): Shown {
  const labels = (ids: string[]) => calculator.inputs.filter(({ id }) => ids.includes(id)).map(({ label }) => label);
  switch (outcome.state) {
    case "value": {
      const warnings = outcome.warnings.map((warning) => warningText(warning, calculator));
      return { kind: "value", number: outcome.number, unit: unit.label, warnings };
    }
    case "missing":
      return { kind: "text", text: missingText(labels(outcome.inputs)) };
    case "blocked":
      return { kind: "text", text: blockedText(labels(outcome.inputs)) };
    case "failed":
      return { kind: "text", text: NO_RESULT_TEXT, error: resultErrorText(outcome.error) };
  }
}

/** Every result, the primary one first. One from earlier inputs is never shown as current (SPEC-0002 R-11). */
export function shownResults(
  answer: LatestAnswer<Evaluation>,
  last: Evaluation | null,
  calculator: Calculator,
): ShownResult[] {
  return calculator.outputs.map(({ id, label, kind, units }) => {
    const result = last?.outputs.find((output) => output.id === id);
    const current = answer.status === "answered";
    const shown: Shown =
      current && result !== undefined
        ? showOutcome(result, calculator)
        : { kind: "text", text: answer.status === "failed" ? NO_RESULT_TEXT : CALCULATING_TEXT };
    const scale = result?.scale ?? null;
    return {
      id,
      label,
      kind,
      unit: result?.unit ?? null,
      units,
      model: result?.model ?? null,
      shown,
      scale: current || scale === null ? scale : { ...scale, marker: null },
    };
  });
}

/** The results in words, for a screen reader. */
export function spokenResults(results: readonly ShownResult[]): string {
  return results
    .map(({ label, shown }) =>
      shown.kind === "value"
        ? [`${label}: ${shown.number} ${shown.unit}.`, ...shown.warnings.map((text) => `Warning: ${text}`)].join(" ")
        : [`${label}: ${shown.text}.`, shown.error].filter((part) => part !== undefined).join(" "),
    )
    .join(" ");
}
