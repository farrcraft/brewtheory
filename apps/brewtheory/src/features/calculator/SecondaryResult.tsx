import { useId } from "react";
import { DetailButton } from "./DetailButton";
import { ResultMessages } from "./ResultMessages";
import { ResultUnit } from "./ResultUnit";
import styles from "./SecondaryResult.module.css";
import type { ShownResult } from "./shown";

export function SecondaryResult({ result }: { result: ShownResult }) {
  const { id, label, model, shown } = result;
  const labelId = useId();
  return (
    <div className={styles.result} role="group" aria-labelledby={labelId}>
      <h2 className={styles.label} id={labelId}>
        {label}
      </h2>
      <p className={styles.reading}>
        {shown.kind === "value" ? (
          <span className={styles.number}>{shown.number}</span>
        ) : (
          <span className={styles.text}>{shown.text}</span>
        )}{" "}
        <ResultUnit result={result} className={styles.unit} />
      </p>
      <div className={styles.foot}>
        {model !== null && <p className={styles.model}>Model: {model.name}</p>}
        <DetailButton result={id} label={label} />
      </div>
      <ResultMessages shown={shown} />
    </div>
  );
}
