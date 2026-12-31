import type { Calculator, CalculatorForm, EvaluatedField } from "../../commands";
import { NumberField } from "../../components";
import { useSheet } from "../../navigation";
import { inputUnitSheet } from "./UnitSheet";

interface InputFieldProps {
  input: Calculator["inputs"][number];
  /** The core's last answer about the field. */
  field: EvaluatedField;
  /** Whether that answer is about what is in the field now. */
  isCurrent: boolean;
  form: CalculatorForm;
  onChange: (form: CalculatorForm) => void;
}

/** One input of a calculator (SPEC-0002 R-8). */
export function InputField({ input: { id, label, help, units }, field, isCurrent, form, onChange }: InputFieldProps) {
  const { open } = useSheet(inputUnitSheet(id));
  return (
    <NumberField
      label={label}
      help={help}
      // The brewer's own text, while they type (ADR-0011 Decision 6).
      text={form.inputs[id]?.entry.typed ?? field.text}
      onChange={(text) => {
        // It keeps a unit that the brewer has switched to.
        onChange({ ...form, inputs: { ...form.inputs, [id]: { ...form.inputs[id], entry: { typed: text } } } });
      }}
      unit={field.unit.label}
      onUnitClick={units.length > 1 ? open : undefined}
      allowsNegative={field.allowsNegative}
      error={isCurrent ? field.error : null}
    />
  );
}
