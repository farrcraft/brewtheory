import { fireEvent, render, screen, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { HelloCalculator } from "./HelloCalculator";
import { CommandsProvider, NO_FIXTURE_CODE, type CommandClient } from "./commands";
import { createMockClient, mockFixtures } from "./commands/mock";

function fixture(name: string) {
  const found = mockFixtures.units.convertQuantity.find((f) => f.name === name);
  if (found === undefined) throw new Error(`no fixture named ${name}`);
  return found;
}

function convert(sg: string, client: CommandClient = createMockClient()) {
  render(
    <CommandsProvider client={client}>
      <HelloCalculator />
    </CommandsProvider>,
  );
  fireEvent.change(screen.getByLabelText("Gravity (SG)"), { target: { value: sg } });
  fireEvent.click(screen.getByRole("button", { name: "Convert" }));
}

describe("HelloCalculator", () => {
  it("shows the core's display string and the model's id", async () => {
    const { ok } = fixture("normal");
    convert("1.05");

    const result = await screen.findByLabelText("Result");
    expect(within(result).getByText(ok?.display ?? "")).toBeInTheDocument();
    expect(within(result).getByText("gravity.buhl_2023_eq41")).toBeInTheDocument();
    expect(within(result).queryByText("Warnings")).not.toBeInTheDocument();
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  it("shows a warning's code next to the value", async () => {
    convert("1.14");

    const result = await screen.findByLabelText("Result");
    expect(within(result).getByText("32.2 °P")).toBeInTheDocument();
    expect(within(result).getByText("Warnings")).toBeInTheDocument();
    expect(within(result).getByText("calc.outside_validated_range")).toBeInTheDocument();
  });

  it("shows an error's code instead of a value", async () => {
    convert("1.4");

    expect(await screen.findByRole("alert")).toHaveTextContent("units.out_of_range");
    expect(screen.queryByLabelText("Result")).not.toBeInTheDocument();
  });

  it("never computes a value the mock has no fixture for", async () => {
    convert("1.06");

    expect(await screen.findByRole("alert")).toHaveTextContent(NO_FIXTURE_CODE);
  });

  it("sends the reading as an SG quantity, converted to °P", async () => {
    const calls: unknown[] = [];
    const mock = createMockClient();
    const spy: CommandClient = {
      ...mock,
      units: {
        ...mock.units,
        convertQuantity: (value, kind, to) => {
          calls.push({ value, kind, to });
          return mock.units.convertQuantity(value, kind, to);
        },
      },
    };
    convert("1.05", spy);

    await screen.findByLabelText("Result");
    expect(calls).toEqual([{ value: { value: 1.05, unit: "sg" }, kind: "gravity", to: "plato" }]);
  });

  it("can't convert an empty field", () => {
    render(
      <CommandsProvider client={createMockClient()}>
        <HelloCalculator />
      </CommandsProvider>,
    );
    expect(screen.getByRole("button", { name: "Convert" })).toBeDisabled();
  });
});
