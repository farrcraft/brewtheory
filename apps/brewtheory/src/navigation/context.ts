import { createContext, useContext } from "react";
import type { Screen } from "./screen";

export interface Navigation {
  screen: Screen;
  /** Whether the screen has changed since the app started. */
  moved: boolean;
  /** The name of the open sheet. */
  sheet: string | null;
  /** Opens a screen on top of this one. */
  open: (screen: Screen) => void;
  /** Goes back one screen or sheet, or to home if there is nothing to go back to. Repeated calls count once. */
  goBack: () => void;
  openSheet: (name: string) => void;
  /** Goes back if this sheet is the open one. */
  closeSheet: (name: string) => void;
}

export const NavigationContext = createContext<Navigation | null>(null);

export function useNavigation(): Navigation {
  const navigation = useContext(NavigationContext);
  if (navigation === null) {
    throw new Error("useNavigation must be used inside <NavigationProvider>");
  }
  return navigation;
}

/**
 * One sheet of a screen, by a name that is unique on that screen. Pass `isOpen` and `close` to `<Sheet>`. It is open when
 * the current history entry names it, so Android's back button closes it (ADR-0011 Decision 2).
 */
export function useSheet(name: string): { isOpen: boolean; open: () => void; close: () => void } {
  const { sheet, openSheet, closeSheet } = useNavigation();
  return {
    isOpen: sheet === name,
    open: () => {
      openSheet(name);
    },
    close: () => {
      closeSheet(name);
    },
  };
}
