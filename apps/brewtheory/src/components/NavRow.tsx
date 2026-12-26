import { useId } from "react";
import { BaseButton } from "./BaseButton";
import styles from "./NavRow.module.css";

interface NavRowProps {
  name: string;
  description: string;
  onClick: () => void;
}

/** A full-width row that opens a screen, with a line that says what it is for. */
export function NavRow({ name, description, onClick }: NavRowProps) {
  const id = useId();
  return (
    <BaseButton
      className={styles.row}
      aria-labelledby={`${id}name`}
      aria-describedby={`${id}description`}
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
