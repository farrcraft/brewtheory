import { useId } from "react";
import { ResultMessages } from "./ResultMessages";
import styles from "./SecondaryResult.module.css";
import type { ShownResult } from "./shown";

export function SecondaryResult({ result: { label, model, shown } }: { result: ShownResult }) {
  const labelId = useId();
  return (
    <div className={styles.result} role="group" aria-labelledby={labelId}>
      <h2 className={styles.label} id={labelId}>
        {label}
      </h2>
      <p className={styles.reading}>
        {shown.kind === "value" ? (
          <>
            <span className={styles.number}>{shown.number}</span> <span className={styles.unit}>{shown.unit}</span>
          </>
        ) : (
          <span className={styles.text}>{shown.text}</span>
        )}
      </p>
      {model !== null && <p className={styles.model}>Model: {model}</p>}
      <ResultMessages shown={shown} />
    </div>
  );
}
