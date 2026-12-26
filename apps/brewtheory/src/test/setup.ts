import "@testing-library/jest-dom/vitest";
import { cleanup } from "@testing-library/react";
import { afterEach } from "vitest";

afterEach(() => {
  cleanup();
  // The mock client keeps the preferences there.
  localStorage.clear();
  window.history.replaceState(null, "", "/");
});
