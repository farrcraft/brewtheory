import { useId } from "react";
import { BaseButton } from "./BaseButton";
import styles from "./NavRow.module.css";

interface NavRowProps {
  name: string;
  description: string;
  /** Whether it opens a sheet instead. */
  opensSheet?: boolean;
  onClick: () => void;
}

/** A full-width row that opens a screen or a sheet, with a line that says what it is for. */
export function NavRow({ name, description, opensSheet = false, onClick }: NavRowProps) {
  const id = useId();
  return (
    <BaseButton
      className={styles.row}
      aria-labelledby={`${id}name`}
      aria-describedby={`${id}description`}
      aria-haspopup={opensSheet ? "dialog" : undefined}
      onClick={onClick}
    >
      <span className={styles.name} id={`${id}name`}>
        {name}
      </span>
      <span className={styles.description} id={`${id}description`}>
        {description}
      </span>
    </BaseButton>
  );
}
