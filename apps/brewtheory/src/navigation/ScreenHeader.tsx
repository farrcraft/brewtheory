import { useLayoutEffect, useRef } from "react";
import { BackIcon, Button, IconButton } from "../components";
import { useNavigation } from "./context";
import styles from "./ScreenHeader.module.css";

const APP_NAME = "BrewTheory";

interface ScreenHeaderProps {
  /** The screen's name, or nothing on the home screen, which has the app's. */
  title?: string;
  /** The accessible name of the button that goes back, on every screen but home. */
  back?: string;
  /** Whether the Units screen is one tap away, as it is from home and every calculator (SPEC-0002 R-4). */
  opensUnits?: boolean;
}

/** The top of every screen. When the brewer comes to the screen, its heading takes focus and names the window. */
export function ScreenHeader({ title, back, opensUnits = false }: ScreenHeaderProps) {
  const { goBack, moved, open } = useNavigation();
  const heading = useRef<HTMLHeadingElement>(null);

  useLayoutEffect(() => {
    document.title = title === undefined ? APP_NAME : `${title} · ${APP_NAME}`;
  }, [title]);

  useLayoutEffect(() => {
    if (!moved) return;
    // The last screen may have been scrolled down.
    document.body.scrollTop = 0;
    heading.current?.focus({ preventScroll: true });
  }, [moved]);

  return (
    <header className={styles.header}>
      {back !== undefined && <IconButton label={back} icon={<BackIcon />} onClick={goBack} />}
      <h1 className={styles.title} ref={heading} tabIndex={-1}>
        {title ?? APP_NAME}
      </h1>
      {opensUnits && (
        <Button
          onClick={() => {
            open({ name: "units" });
          }}
        >
          Units
        </Button>
      )}
    </header>
  );
}
