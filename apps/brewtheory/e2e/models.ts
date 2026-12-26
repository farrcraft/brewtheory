import type { Page } from "@playwright/test";

/** Opens the app as a brewer whose default model for Reference A is the one with a validated range on its result. */
export const useGentleModel = (page: Page) =>
  page.addInitScript(() => {
    // MOCK_CALCULATORS_KEY in the mock client.
    localStorage.setItem(
      "brewtheory.mock.calculators",
      JSON.stringify({ reference_a: { inputs: {}, models: { temperature: "gentle" } } }),
    );
  });
