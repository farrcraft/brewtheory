import { useId } from "react";
import type { ErrorDto } from "../commands";
import { fieldErrorText } from "../messages";
import { Message } from "./Message";
import styles from "./NumberField.module.css";
import { UnitButton } from "./UnitButton";

interface NumberFieldProps {
  label: string;
  help?: string | null;
  /** The raw text. The core reads it, never this component (ADR-0011 Decision 6). */
  text: string;
  onChange: (text: string) => void;
  /** The unit's label. */
  unit: string;
  /** Opens the unit choice. Without it the unit is plain text, for a field with only one. */
  onUnitClick?: () => void;
  /** Whether the field takes values below zero, as the core says for its current unit. */
  allowsNegative: boolean;
  /** Why the core rejects the text. */
  error?: ErrorDto | null;
}

/** A labelled number with its unit, help text, and error. */
export function NumberField({
  label,
  help,
  text,
  onChange,
  unit,
  onUnitClick,
  allowsNegative,
  error,
}: NumberFieldProps) {
  const id = useId();
  const ids = { unit: `${id}unit`, help: `${id}help`, error: `${id}error` };
  const hasHelp = help != null;
  const hasError = error != null;
  const describedBy = [onUnitClick === undefined && ids.unit, hasHelp && ids.help, hasError && ids.error].filter(
    (part) => part !== false,
  );

  return (
    <div className={styles.field}>
      <label className={styles.label} htmlFor={id}>
        {label}
      </label>
      <div className={styles.row}>
        <input
          className={styles.input}
          id={id}
          type="text"
          // iOS's decimal keyboard has no minus sign, and of its other keyboards only the full one has both keys.
          inputMode={allowsNegative ? "text" : "decimal"}
          autoComplete="off"
          autoCorrect="off"
          autoCapitalize="off"
          spellCheck={false}
          value={text}
          aria-invalid={hasError}
          aria-describedby={describedBy.length > 0 ? describedBy.join(" ") : undefined}
          onChange={(event) => {
            onChange(event.target.value);
          }}
        />
        {onUnitClick === undefined ? (
          <span className={styles.unit} id={ids.unit}>
            {unit}
          </span>
        ) : (
          <UnitButton unit={unit} of={label} onClick={onUnitClick} />
        )}
      </div>
      {hasHelp && (
        <p className={styles.help} id={ids.help}>
          {help}
        </p>
      )}
      {hasError && (
        <Message kind="error" id={ids.error}>
          {fieldErrorText(error, label)}
        </Message>
      )}
    </div>
  );
}
