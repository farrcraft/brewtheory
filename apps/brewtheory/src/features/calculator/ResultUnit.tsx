import { UnitButton } from "../../components";
import { useSheet } from "../../navigation";
import type { ShownResult } from "./shown";
import { resultUnitSheet } from "./UnitSheet";

interface ResultUnitProps {
  result: ShownResult;
  /** The style of a unit that is only text. */
  className: string | undefined;
  onPlate?: boolean;
}

/**
 * A result's unit, beside its number. One that can be switched is a button, which stays without a value, because the
 * scale's numbers are in that unit too (SPEC-0001 R-18).
 */
export function ResultUnit({ result: { id, label, shown, unit, units }, className, onPlate }: ResultUnitProps) {
  const { open } = useSheet(resultUnitSheet(id));
  if (unit !== null && units.length > 1) {
    return <UnitButton unit={unit.label} of={label} onPlate={onPlate} onClick={open} />;
  }
  return shown.kind === "value" ? <span className={className}>{shown.unit}</span> : null;
}
