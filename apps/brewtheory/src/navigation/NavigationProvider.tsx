import { startTransition, useEffect, useRef, useState, type ReactNode } from "react";
import { NavigationContext } from "./context";
import { currentEntry, pushEntry, replaceEntry } from "./entry";
import { pathOf, screenAt, type Screen } from "./screen";

/** Keeps the shown screen and sheet in step with the browser's history (ADR-0011 Decisions 1 to 3). */
export function NavigationProvider({ children }: { children: ReactNode }) {
  const [shown, setShown] = useState(() => ({ path: window.location.pathname, moved: false }));
  const [sheet, setSheet] = useState(() => currentEntry().sheet);
  /** Whether the browser has yet to report that it went back. */
  const goingBack = useRef(false);

  /** Shows what the current history entry says. */
  function follow() {
    setSheet(currentEntry().sheet);
    const path = window.location.pathname;
    // A transition keeps the old screen until the new one's code has loaded.
    startTransition(() => {
      setShown((previous) => (previous.path === path ? previous : { path, moved: true }));
    });
  }

  useEffect(() => {
    const onPopState = () => {
      goingBack.current = false;
      follow();
    };
    window.addEventListener("popstate", onPopState);
    return () => {
      window.removeEventListener("popstate", onPopState);
    };
  }, []);

  function open(screen: Screen) {
    const path = pathOf(screen);
    // A second click on the same control finds the first one's entry already there.
    if (goingBack.current || path === window.location.pathname) return;
    pushEntry(null, path);
    follow();
  }

  function openSheet(name: string) {
    if (goingBack.current || currentEntry().sheet === name) return;
    pushEntry(name);
    follow();
  }

  function goBack() {
    if (goingBack.current) return;
    if (currentEntry().depth > 0) {
      goingBack.current = true;
      window.history.back();
    } else {
      replaceEntry(pathOf({ name: "home" }));
      follow();
    }
  }

  function closeSheet(name: string) {
    // It may ask again after it has closed, and that mustn't leave the screen.
    if (currentEntry().sheet === name) goBack();
  }

  return (
    <NavigationContext
      value={{ screen: screenAt(shown.path), moved: shown.moved, sheet, open, goBack, openSheet, closeSheet }}
    >
      {children}
    </NavigationContext>
  );
}
