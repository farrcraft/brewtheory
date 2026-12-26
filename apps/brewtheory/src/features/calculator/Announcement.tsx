import { useEffect, useState } from "react";
import styles from "./Announcement.module.css";

/** Long enough for a brewer to type the next digit, so that a screen reader doesn't read a result for each one. */
const SETTLED_AFTER_MS = 500;

/** Tells a screen reader what changed, without moving focus (SPEC-0002 R-22). */
export function Announcement({ text }: { text: string }) {
  const [settled, setSettled] = useState("");

  useEffect(() => {
    const timer = window.setTimeout(() => {
      setSettled(text);
    }, SETTLED_AFTER_MS);
    return () => {
      window.clearTimeout(timer);
    };
  }, [text]);

  return (
    <p className={styles.announcement} aria-live="polite" aria-atomic="true">
      {settled}
    </p>
  );
}
