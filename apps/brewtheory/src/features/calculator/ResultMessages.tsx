import { Message } from "../../components";
import styles from "./ResultMessages.module.css";
import type { Shown } from "./shown";

/** Why a result needs care, or why there is none. It goes directly under the result (SPEC-0002 R-12). */
export function ResultMessages({ shown }: { shown: Shown }) {
  const warnings = shown.kind === "value" ? shown.warnings : [];
  const error = shown.kind === "text" ? shown.error : undefined;
  if (warnings.length === 0 && error === undefined) return null;
  return (
    <div className={styles.messages}>
      {warnings.map((text) => (
        <Message kind="warning" key={text}>
          {text}
        </Message>
      ))}
      {error !== undefined && <Message kind="error">{error}</Message>}
    </div>
  );
}
