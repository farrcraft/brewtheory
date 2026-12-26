import "@testing-library/jest-dom/vitest";
import { cleanup } from "@testing-library/react";
import { afterEach, vi } from "vitest";

// jsdom has no layout, so nothing is ever resized.
vi.stubGlobal(
  "ResizeObserver",
  class {
    observe = () => undefined;
    disconnect = () => undefined;
  },
);

afterEach(() => {
  cleanup();
  // The mock client keeps the preferences there.
  localStorage.clear();
  window.history.replaceState(null, "", "/");
});
