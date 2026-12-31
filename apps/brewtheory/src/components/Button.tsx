import type { ReactNode, Ref } from "react";
import { BaseButton } from "./BaseButton";
import styles from "./Button.module.css";

interface ButtonProps {
  /** `primary` is the one action a screen or sheet is for. `plate` is for an action on the plate, on its cobalt. */
  variant?: "primary" | "secondary" | "plate";
  /** The accessible name, where the words alone don't say what the button is about. It starts with those words. */
  label?: string;
  /** Whether it opens a sheet. */
  opensSheet?: boolean;
  onClick: () => void;
  /** For moving focus to it. */
  ref?: Ref<HTMLButtonElement>;
  children: ReactNode;
}

export function Button({ variant = "secondary", label, opensSheet = false, onClick, ref, children }: ButtonProps) {
  return (
    <BaseButton
      ref={ref}
      className={styles.button}
      data-variant={variant}
      aria-label={label}
      aria-haspopup={opensSheet ? "dialog" : undefined}
      onClick={onClick}
    >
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
