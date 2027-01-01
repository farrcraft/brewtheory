import { useLayoutEffect, useRef } from "react";
import { BackIcon, Button, IconButton } from "../components";
import { useNavigation } from "./context";
import styles from "./ScreenHeader.module.css";

const APP_NAME = "BrewTheory";
const LABELS = { units: "Units", about: "About" };

interface ScreenHeaderProps {
  /** The screen's name, or nothing on the home screen, which has the app's. */
  title?: string;
  /** The accessible name of the button that goes back, on every screen but home. */
  back?: string;
  /** The screens that are one tap away: Units from home and every calculator (SPEC-0002 R-4), and About from home. */
  opens?: readonly (keyof typeof LABELS)[];
}

/** The top of every screen. When the brewer comes to the screen, its heading takes focus and names the window. */
export function ScreenHeader({ title, back, opens = [] }: ScreenHeaderProps) {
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
      {opens.map((name) => (
        <Button
          key={name}
          onClick={() => {
            open({ name });
          }}
        >
          {LABELS[name]}
        </Button>
      ))}
    </header>
  );
}
