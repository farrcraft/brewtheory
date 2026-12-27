import { useId, useLayoutEffect, useRef, type ReactNode } from "react";
import { IconButton } from "./Button";
import { CloseIcon } from "./icons";
import styles from "./Sheet.module.css";

interface SheetProps {
  /** Decided outside: a sheet is open when the current history entry names it (ADR-0011 Decision 2). */
  open: boolean;
  /**
   * Asks to close, from the Close button or Escape. The sheet closes once `open` is false. Pressing Escape twice can ask
   * twice.
   */
  onClose: () => void;
  title: string;
  children: ReactNode;
}

/** A modal dialog: a bottom sheet on a phone, and a side panel on desktop. */
export function Sheet({ open, onClose, title, children }: SheetProps) {
  const dialog = useRef<HTMLDialogElement>(null);
  const titleId = useId();

  useLayoutEffect(() => {
    const element = dialog.current;
    if (!open || element === null) return;
    const opener = document.activeElement;
    element.showModal();
    return () => {
      element.close();
      if (opener instanceof HTMLElement) opener.focus();
    };
  }, [open]);

  return (
    <dialog
      ref={dialog}
      className={styles.sheet}
      aria-labelledby={titleId}
      onCancel={(event) => {
        event.preventDefault();
        onClose();
      }}
      onClose={(event) => {
        // The browser may close the dialog itself on a second Escape. Any other close follows `open`.
        if (open && !event.currentTarget.open) onClose();
      }}
    >
      {open && (
        <>
          <header className={styles.header}>
            <h2 id={titleId}>{title}</h2>
            <IconButton label="Close" icon={<CloseIcon />} onClick={onClose} />
          </header>
          {/* It takes focus so that the keyboard can scroll it, also when it holds only text. */}
          <div className={styles.body} role="region" aria-labelledby={titleId} tabIndex={0}>
            {children}
          </div>
        </>
      )}
    </dialog>
  );
}
