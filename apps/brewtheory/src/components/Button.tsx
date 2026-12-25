import type { ReactNode } from "react";
import { BaseButton } from "./BaseButton";
import styles from "./Button.module.css";

interface ButtonProps {
  /** `primary` is the one action a screen or sheet is for. */
  variant?: "primary" | "secondary";
  onClick: () => void;
  children: ReactNode;
}

export function Button({ variant = "secondary", onClick, children }: ButtonProps) {
  return (
    <BaseButton className={styles.button} data-variant={variant} onClick={onClick}>
      {children}
    </BaseButton>
  );
}

interface IconButtonProps {
  /** The button's accessible name, because the icon stands alone. */
  label: string;
  icon: ReactNode;
  onClick: () => void;
}

export function IconButton({ label, icon, onClick }: IconButtonProps) {
  return (
    <BaseButton className={styles.iconButton} aria-label={label} onClick={onClick}>
      {icon}
    </BaseButton>
  );
}
