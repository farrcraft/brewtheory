import { fireEvent, render, screen } from "@testing-library/react";
import { CommandsProvider, type CommandClient } from "../../commands";
import { createMockClient, mockFixtures } from "../../commands/mock";
import { CalculatorScreen } from "./CalculatorScreen";
import { NavigationProvider } from "../../navigation";
import { CalculatorFormsProvider } from "../../session";

const calculators = mockFixtures.calculators.listCalculators[0]?.ok?.flatMap((group) => group.calculators) ?? [];

type CalculatorsClient = CommandClient["calculators"];
export type Evaluate = CalculatorsClient["evaluateCalculator"];

/** For tests: opens a calculator's screen. `replace` can change what the mock's commands do. */
export async function openCalculator(
  id: string,
  replace: (mock: CalculatorsClient) => Partial<CalculatorsClient> = () => ({}),
) {
  const mock = createMockClient();
  await mock.preferences.loadPreferences({ decimalSeparator: ".", language: "en-US" });
  await mock.calculators.loadCalculators();
  const calculator = calculators.find((each) => each.id === id);
  if (calculator === undefined) throw new Error(`no calculator ${id}`);
  render(
    <CommandsProvider client={{ ...mock, calculators: { ...mock.calculators, ...replace(mock.calculators) } }}>
      <CalculatorFormsProvider>
        <NavigationProvider>
          <CalculatorScreen calculator={calculator} />
        </NavigationProvider>
      </CalculatorFormsProvider>
    </CommandsProvider>,
  );
}

export const field = (name: string) => screen.findByRole("textbox", { name });
export const type = async (name: string, value: string) => {
  fireEvent.change(await field(name), { target: { value } });
};
export const temperature = () => screen.getByRole("group", { name: "Test temperature" });
export const extract = () => screen.getByRole("group", { name: "Gravity in °P" });
