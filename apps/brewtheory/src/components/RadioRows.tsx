import { useId, useState } from "react";
import styles from "./RadioRows.module.css";

export interface RadioOption {
  id: string;
  label: string;
}

interface RadioRowsProps {
  /** What is being chosen. */
  legend: string;
  options: readonly RadioOption[];
  /** The id of the chosen option. */
  value: string;
  /** The arrow keys choose too, one row at a time, so this mustn't close the sheet that the rows are in. */
  onChange: (id: string) => void;
}

/** A short list to pick one from, with a full-width row for each option. */
export function RadioRows({ legend, options, value, onChange }: RadioRowsProps) {
  const name = useId();
  // WebKit drops `:focus-visible` from a radio that an arrow key moves to.
  const [byKeyboard, setByKeyboard] = useState(false);
  return (
    <fieldset
      className={styles.group}
      data-keyboard={byKeyboard}
      onKeyDown={() => {
        setByKeyboard(true);
      }}
      onPointerDown={() => {
        setByKeyboard(false);
      }}
    >
      <legend className={styles.legend}>{legend}</legend>
      <div className={styles.rows}>
        {options.map((option) => (
          <label className={styles.row} key={option.id}>
            <input
              className={styles.radio}
              type="radio"
              name={name}
              checked={option.id === value}
              onChange={() => {
                onChange(option.id);
              }}
            />
            {option.label}
          </label>
        ))}
      </div>
    </fieldset>
  );
}
