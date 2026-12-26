import { useLayoutEffect, useRef } from "react";
import { BackIcon, IconButton } from "../components";
import { useNavigation } from "./context";
import styles from "./ScreenHeader.module.css";

const APP_NAME = "BrewTheory";

interface ScreenHeaderProps {
  /** The screen's name, or nothing on the home screen, which has the app's. */
  title?: string;
  /** The accessible name of the button that goes back, on every screen but home. */
  back?: string;
}

/** The top of every screen. When the brewer comes to the screen, its heading takes focus and names the window. */
export function ScreenHeader({ title, back }: ScreenHeaderProps) {
  const { goBack, moved } = useNavigation();
  const heading = useRef<HTMLHeadingElement>(null);

  useLayoutEffect(() => {
    document.title = title === undefined ? APP_NAME : `${title} · ${APP_NAME}`;
  }, [title]);

  useLayoutEffect(() => {
    if (!moved) return;
    // The last screen may have been scrolled down.
    document.documentElement.scrollTop = 0;
    heading.current?.focus({ preventScroll: true });
  }, [moved]);

  return (
    <header className={styles.header}>
      {back !== undefined && <IconButton label={back} icon={<BackIcon />} onClick={goBack} />}
      <h1 className={styles.title} ref={heading} tabIndex={-1}>
        {title ?? APP_NAME}
      </h1>
    </header>
  );
}
