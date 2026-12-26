import type { ReactNode } from "react";
import { ErrorIcon, WarningIcon } from "./icons";
import styles from "./Message.module.css";

interface MessageProps {
  /** A result with a warning still stands. An error means that there is no value. */
  kind: "warning" | "error";
  id?: string;
  children: ReactNode;
}

/** A warning or an error. Its icon and that icon's name say which, not only its color (SPEC-0002 R-12). */
export function Message({ kind, id, children }: MessageProps) {
  return (
    <div className={styles.message} data-kind={kind} id={id}>
      {kind === "warning" ? <WarningIcon label="Warning" /> : <ErrorIcon label="Error" />}
      <span className={styles.text}>{children}</span>
    </div>
  );
}
