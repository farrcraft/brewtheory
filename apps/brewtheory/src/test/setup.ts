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

// Nor does it scroll.
Element.prototype.scrollIntoView = () => undefined;

// jsdom has no modal dialogs either. The E2E tests use the real ones.
HTMLDialogElement.prototype.showModal = function () {
  this.open = true;
};
HTMLDialogElement.prototype.close = function () {
  this.open = false;
};

afterEach(() => {
  cleanup();
  // The mock client keeps the preferences there.
  localStorage.clear();
  window.history.replaceState(null, "", "/");
});
