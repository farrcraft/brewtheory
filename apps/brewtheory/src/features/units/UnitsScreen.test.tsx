import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { expect, it } from "vitest";
import UnitsScreen from ".";
import { CommandsProvider, type CommandClient } from "../../commands";
import { createMockClient } from "../../commands/mock";
import { NavigationProvider } from "../../navigation";
import { CalculatorFormsProvider, PreferencesProvider } from "../../session";

type PreferencesClient = CommandClient["preferences"];

async function openUnits(replace: Partial<PreferencesClient> = {}, loads = true) {
  const mock = createMockClient();
  const loaded = await mock.preferences.loadPreferences({ decimalSeparator: ".", language: "en-US" });
  render(
    <CommandsProvider client={{ ...mock, preferences: { ...mock.preferences, ...replace } }}>
      <CalculatorFormsProvider saved={{}}>
        <PreferencesProvider initial={loads && loaded.status === "ok" ? loaded.data : null} groups={[]}>
          <NavigationProvider>
            <UnitsScreen />
          </NavigationProvider>
        </PreferencesProvider>
      </CalculatorFormsProvider>
    </CommandsProvider>,
  );
}

const unitOf = (label: string) =>
  screen.queryByRole("button", { name: new RegExp(`, unit of ${label}$`), hidden: true });
const system = () => within(screen.getByRole("group", { name: "Unit system" }));
const press = (name: string | RegExp) => {
  fireEvent.click(screen.getByRole("button", { name }));
};
const sheet = () => within(screen.getByRole("dialog"));

it("shows each quantity in its default unit, which follows the system (SPEC-0001 AC-21)", async () => {
  await openUnits();
  expect(system().getByRole("radio", { name: "US" })).toBeChecked();
  expect(unitOf("Batch volume")).toHaveTextContent("gal");
  expect(unitOf("Color")).toHaveTextContent("SRM");
  expect(screen.getAllByRole("listitem")).toHaveLength(13);
  expect(unitOf("Percentage")).toBeNull();

  fireEvent.click(system().getByRole("radio", { name: "Metric" }));
  await waitFor(() => {
    expect(unitOf("Batch volume")).toHaveTextContent("L");
  });
  expect(unitOf("Color")).toHaveTextContent("EBC");
  expect(system().getByRole("radio", { name: "Metric" })).toBeChecked();
});

it("marks a unit that the brewer chose, and can return it to the default (SPEC-0001 R-17)", async () => {
  await openUnits();
  press("SG, unit of Gravity");
  expect(sheet().getByRole("status")).toHaveTextContent("This is the US default.");
  fireEvent.click(sheet().getByRole("radio", { name: "°P" }));
  await waitFor(() => {
    expect(unitOf("Gravity")).toHaveTextContent("°P");
  });
  expect(screen.getByText("Your choice")).toBeInTheDocument();
  expect(sheet().getByRole("status")).toHaveTextContent("You chose this unit.");

  fireEvent.click(sheet().getByRole("button", { name: "Use the US default" }));
  await waitFor(() => {
    expect(unitOf("Gravity")).toHaveTextContent("SG");
  });
  expect(screen.queryByText("Your choice")).not.toBeInTheDocument();
  expect(sheet().getByRole("status")).toHaveFocus();
});

it("says so when a change can't be saved, and changes nothing", async () => {
  await openUnits({
    setUnitSystem: () => Promise.resolve({ status: "error", error: { code: "preferences.save_failed", params: {} } }),
  });
  fireEvent.click(system().getByRole("radio", { name: "Metric" }));
  expect(await screen.findByText(/^Couldn't save your units/)).toBeInTheDocument();
  expect(system().getByRole("radio", { name: "US" })).toBeChecked();
  expect(unitOf("Batch volume")).toHaveTextContent("gal");
});

it("says so when the preferences couldn't be loaded", async () => {
  await openUnits({}, false);
  expect(screen.getByText("Couldn't load your unit preferences.")).toBeInTheDocument();
  expect(screen.queryByRole("radio")).not.toBeInTheDocument();
});
