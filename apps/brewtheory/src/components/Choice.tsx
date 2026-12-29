import { useRef, useState } from "react";
import type { ErrorDto } from "../commands";
import { commandErrorText } from "../messages";
import { Button } from "./Button";
import styles from "./Choice.module.css";
import { Message } from "./Message";
import { RadioRows, type RadioOption } from "./RadioRows";

/** What came of a choice: an error, or `null` if it was made. */
type Outcome = Promise<ErrorDto | null>;

interface ChoiceProps {
  legend: string;
  options: readonly RadioOption[];
  /** The id of the chosen option. */
  value: string;
  onChoose: (id: string) => Outcome;
  /** What the choice amounts to, such as whether it is the default. */
  status: string;
  /** What else can be done about it, such as making it the default. */
  actions: readonly { label: string; run: () => Outcome }[];
}

/** A choice between a few options, with what it amounts to, and what went wrong if it couldn't be made. */
export function Choice({ legend, options, value, onChoose, status, actions }: ChoiceProps) {
  const [error, setError] = useState<ErrorDto | null>(null);
  const statusText = useRef<HTMLParagraphElement>(null);
  const settle = async (outcome: Outcome) => {
    const failure = await outcome;
    setError(failure);
    return failure === null;
  };

  return (
    <div className={styles.choice}>
      <RadioRows
        legend={legend}
        options={options}
        value={value}
        onChange={(id) => {
          void settle(onChoose(id));
        }}
      />
      <p className={styles.status} ref={statusText} tabIndex={-1} role="status">
        {status}
      </p>
      {error !== null && <Message kind="error">{commandErrorText(error)}</Message>}
      {actions.map(({ label, run }) => (
        <Button
          key={label}
          onClick={() => {
            void settle(run()).then((done) => {
              // The button that was pressed goes away, and focus would go with it.
              if (done) statusText.current?.focus();
            });
          }}
        >
          {label}
        </Button>
      ))}
    </div>
  );
}
