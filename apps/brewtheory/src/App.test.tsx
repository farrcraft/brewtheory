import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { App } from "./App";
import { CommandsProvider, type CommandClient, type CommandResult, type Locale } from "./commands";
import { createMockClient, mockFixtures } from "./commands/mock";

// The real list takes seconds to put together. The E2E tests cover it.
vi.mock("virtual:third-party", () => ({ default: { packages: [], texts: [] } }));

function renderWith(client: CommandClient) {
  return render(
    <CommandsProvider client={client}>
      <App />
    </CommandsProvider>,
  );
}

const failed = <T,>(): Promise<CommandResult<T>> =>
  Promise.resolve({ status: "error", error: { code: "app.internal", params: {} } });

describe("App", () => {
  it("opens to the calculators that the core lists", async () => {
    renderWith(createMockClient());

    expect(await screen.findByRole("heading", { name: "BrewTheory" })).toBeInTheDocument();
    const calculators = mockFixtures.calculators.listCalculators[0]?.ok?.flatMap((group) => group.calculators) ?? [];
    expect(calculators.length).toBeGreaterThan(0);
    for (const { name } of calculators) {
      expect(screen.getByRole("button", { name })).toBeInTheDocument();
    }
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  it("flags mock data", async () => {
    renderWith(createMockClient());

    expect(await screen.findByRole("status")).toHaveTextContent("Mock commands");
  });

  it("opens a calculator and returns home", async () => {
    renderWith(createMockClient());

    fireEvent.click(await screen.findByRole("button", { name: "Reference A" }));
    expect(await screen.findByRole("heading", { name: "Reference A" })).toHaveFocus();
    fireEvent.click(screen.getByRole("button", { name: "Home" }));
    expect(await screen.findByRole("heading", { name: "BrewTheory" })).toHaveFocus();
  });

  it("shows the core's version on the About screen", async () => {
    renderWith(createMockClient());

    fireEvent.click(await screen.findByRole("button", { name: "About" }));
    expect(await screen.findByRole("heading", { name: "About" })).toHaveFocus();
    expect(screen.getByText(`Version ${mockFixtures.appInfo.version}`)).toBeInTheDocument();
  });

  it("shows home for a calculator that doesn't exist", async () => {
    window.history.replaceState(null, "", "/calculators/gone");
    renderWith(createMockClient());

    expect(await screen.findByRole("button", { name: "Reference A" })).toBeInTheDocument();
  });

  it("loads the preferences with the device's locale before showing a screen", async () => {
    const mock = createMockClient();
    const locales: Locale[] = [];
    let finish: () => void = () => undefined;
    const held = new Promise<void>((resolve) => {
      finish = resolve;
    });
    renderWith({
      ...mock,
      preferences: {
        ...mock.preferences,
        loadPreferences: async (locale) => {
          locales.push(locale);
          await held;
          return mock.preferences.loadPreferences(locale);
        },
      },
    });

    await screen.findByRole("status");
    expect(locales).toEqual([{ decimalSeparator: ".", language: "en-US" }]);
    expect(screen.queryByRole("heading")).not.toBeInTheDocument();
    finish();
    expect(await screen.findByRole("heading", { name: "BrewTheory" })).toBeInTheDocument();
  });

  it("keeps working when something can't be loaded, and says what", async () => {
    const mock = createMockClient();
    vi.spyOn(console, "error").mockImplementation(() => undefined);
    renderWith({
      ...mock,
      kind: "tauri",
      appInfo: () => Promise.reject(new Error("boom")),
      preferences: { ...mock.preferences, loadPreferences: failed },
      calculators: { ...mock.calculators, loadCalculators: failed },
    });

    const alert = await screen.findByRole("alert");
    expect(alert).toHaveTextContent("Couldn't load the app information.");
    expect(alert).toHaveTextContent("Couldn't load your unit preferences.");
    expect(alert).toHaveTextContent("Couldn't load your saved inputs.");
    expect(screen.getByRole("button", { name: "Reference A" })).toBeInTheDocument();
    expect(screen.queryByRole("status")).not.toBeInTheDocument();
  });

  it("says so when the calculators can't be listed", async () => {
    const mock = createMockClient();
    renderWith({ ...mock, calculators: { ...mock.calculators, listCalculators: failed } });

    expect(await screen.findByRole("alert")).toHaveTextContent("Couldn't load the calculators.");
    expect(screen.getByRole("heading", { name: "BrewTheory" })).toBeInTheDocument();
  });
});
