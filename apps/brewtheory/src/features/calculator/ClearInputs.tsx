import { useRef } from "react";
import { flushSync } from "react-dom";
import { Button } from "../../components";
import styles from "./ClearInputs.module.css";

interface ClearInputsProps {
  onClear: () => void;
  /** Undoes it, or `null` if there is nothing to undo. */
  onUndo: (() => void) | null;
}

/**
 * Empties the calculator, with a way back (SPEC-0002 R-14). Undo has no timer: it stays until the next edit, so nobody has to
 * be quick.
 */
export function ClearInputs({ onClear, onUndo }: ClearInputsProps) {
  const clearButton = useRef<HTMLButtonElement>(null);
  const message = useRef<HTMLDivElement>(null);
  return (
    <div className={styles.clear}>
      <Button
        ref={clearButton}
        onClick={() => {
          // The message appears below the button, which may be at the edge of the screen.
          flushSync(onClear);
          message.current?.scrollIntoView({ block: "nearest" });
        }}
      >
        Clear
      </Button>
      <div className={styles.message} data-shown={onUndo !== null} ref={message}>
        {/* Always there, because screen readers announce only a change in a live region that they know. */}
        <p className={styles.text} aria-live="polite">
          {onUndo !== null && "Inputs cleared."}
        </p>
        {onUndo !== null && (
          <Button
            onClick={() => {
              onUndo();
              // This button is about to go, and would take the focus with it.
              clearButton.current?.focus();
            }}
          >
            Undo
          </Button>
        )}
      </div>
    </div>
  );
}
