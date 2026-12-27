import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import CalculatorScreen from ".";
import { CommandsProvider, type CommandClient, type CommandResult, type Evaluation } from "../../commands";
import { createMockClient, mockFixtures } from "../../commands/mock";
import { NavigationProvider } from "../../navigation";
import { CalculatorFormsProvider } from "../../session";

const calculators = mockFixtures.calculators.listCalculators[0]?.ok?.flatMap((group) => group.calculators) ?? [];
type Evaluate = CommandClient["calculators"]["evaluateCalculator"];

/** Opens a calculator. `wrap` can change how the mock evaluates. */
async function open(id: string, wrap: (evaluate: Evaluate) => Evaluate = (evaluate) => evaluate) {
  const mock = createMockClient();
  await mock.preferences.loadPreferences({ decimalSeparator: ".", language: "en-US" });
  await mock.calculators.loadCalculators();
  const evaluateCalculator = wrap((...args) => mock.calculators.evaluateCalculator(...args));
  const calculator = calculators.find((each) => each.id === id);
  if (calculator === undefined) throw new Error(`no calculator ${id}`);
  render(
    <CommandsProvider client={{ ...mock, calculators: { ...mock.calculators, evaluateCalculator } }}>
      <CalculatorFormsProvider>
        <NavigationProvider>
          <CalculatorScreen calculator={calculator} />
        </NavigationProvider>
      </CalculatorFormsProvider>
    </CommandsProvider>,
  );
}

const field = (name: string) => screen.findByRole("textbox", { name });
const result = (name: string) => screen.getByRole("group", { name });
const type = async (name: string, value: string) => {
  fireEvent.change(await field(name), { target: { value } });
};
const temperature = () => result("Test temperature");
const extract = () => result("Gravity in °P");
/** Where a result's value is, apart from its scale, which has numbers of its own. */
const reading = (group: HTMLElement) => within(group).getAllByRole("paragraph")[0];

/** Answers with `change` applied to what the mock says. */
const changed =
  (change: (evaluation: Evaluation) => void) =>
  (evaluate: Evaluate): Evaluate =>
  async (...args) => {
    const answer = await evaluate(...args);
    if (answer.status === "ok") change(answer.data);
    return answer;
  };

describe("the calculator screen", () => {
  it("starts with the defaults, and names what is missing instead of showing a number (SPEC-0002 AC-6)", async () => {
    await open("reference_a");
    expect(await field("Volume")).toHaveValue("5.28");
    expect(await field("Gravity")).toHaveValue("");
    for (const each of [temperature(), extract()]) {
      expect(each).toHaveTextContent("Enter gravity");
      expect(reading(each)).not.toHaveTextContent(/\d/);
    }
    await type("Volume", "");
    await waitFor(() => {
      expect(temperature()).toHaveTextContent("Enter volume and gravity");
    });
    expect(extract()).toHaveTextContent("Enter gravity");
  });

  it("names the model of each result, and offers no choice (SPEC-0002 AC-16)", async () => {
    await open("reference_a");
    await field("Gravity");
    expect(temperature()).toHaveTextContent("Model: Steep test model");
    expect(extract()).toHaveTextContent("Model: Buhl cubic");
    expect(screen.queryByText(/Gentle/)).not.toBeInTheDocument();
    expect(screen.queryByRole("radio")).not.toBeInTheDocument();
  });

  it("updates as the brewer types, and keeps their text (SPEC-0002 AC-7)", async () => {
    await open("reference_a");
    for (const [text, value] of [
      ["1", "68.0 °F"],
      ["1.", "68.0 °F"],
      ["1.05", "158.0 °F"],
    ] as const) {
      await type("Gravity", text);
      await waitFor(() => {
        expect(temperature()).toHaveTextContent(value);
      });
      expect(await field("Gravity")).toHaveValue(text);
    }
  });

  it("shows a warning beside the result it is about (SPEC-0002 AC-9)", async () => {
    await open("reference_a");
    await type("Gravity", "1.140");
    expect(await screen.findAllByRole("img", { name: "Warning" })).toHaveLength(2);
    expect(within(extract()).getByText(/^Gravity is outside 1\.000 to 1\.129/)).toBeInTheDocument();
    expect(temperature()).toHaveTextContent("320.0 °F");
    expect(screen.queryByRole("img", { name: "Error" })).not.toBeInTheDocument();
  });

  it("shows no value for an invalid input, and says why at the field (SPEC-0002 AC-8, AC-15)", async () => {
    await open("reference_a");
    await type("Gravity", "1.050");
    await waitFor(() => {
      expect(temperature()).toHaveTextContent("158.0 °F");
    });
    await type("Gravity", "1.350");
    await waitFor(async () => {
      expect(await field("Gravity")).toHaveAccessibleDescription(/Gravity must be .*\d/);
    });
    expect(temperature()).toHaveTextContent("Check gravity");
    expect(temperature()).not.toHaveTextContent("158");
  });

  it("keeps working with codes that it doesn't know (SPEC-0002 AC-14)", async () => {
    const unknown = { code: "future.code", params: {} };
    await open(
      "reference_a",
      changed(({ inputs, outputs }) => {
        if (inputs[0] !== undefined) inputs[0].error = unknown;
        if (outputs[0] !== undefined) outputs[0].outcome = { state: "failed", error: unknown };
      }),
    );
    expect(await field("Volume")).toHaveAccessibleDescription(/This value can't be used/);
    expect(temperature()).toHaveTextContent("No result");
    await type("Gravity", "1.050");
    await waitFor(() => {
      expect(extract()).toHaveTextContent("12.4 °P");
    });
  });

  it("says why there is no result for valid inputs", async () => {
    await open(
      "reference_a",
      changed(({ outputs }) => {
        const outcome = { state: "failed", error: { code: "units.out_of_range", params: {} } } as const;
        if (outputs[1] !== undefined) outputs[1].outcome = outcome;
      }),
    );
    await field("Gravity");
    expect(extract()).toHaveTextContent("No result");
    expect(within(extract()).getByText(/isn't physically possible/)).toBeInTheDocument();
  });

  it("never shows an earlier result while an answer is late, or out of order (SPEC-0002 AC-8)", async () => {
    const held = new Map<string, () => void>();
    await open("reference_a", (evaluate) => async (id, form) => {
      const typed = form.inputs.gravity?.entry.typed;
      if (typed !== undefined && typed !== "1") {
        await new Promise<void>((resolve) => {
          held.set(typed, resolve);
        });
      }
      return evaluate(id, form);
    });
    await type("Gravity", "1");
    await waitFor(() => {
      expect(temperature()).toHaveTextContent("68.0 °F");
    });
    await type("Gravity", "1.05");
    await type("Gravity", "1.1");
    await waitFor(() => {
      expect(temperature()).toHaveTextContent("Calculating…");
    });
    expect(temperature()).not.toHaveTextContent("68.0");
    // The scale stays, but its marker would be an earlier result too (AC-40).
    expect(temperature().querySelector("[data-scale]")).toBeInTheDocument();
    expect(temperature().querySelector("[data-marker]")).not.toBeInTheDocument();
    expect(await field("Gravity")).toHaveValue("1.1");

    await act(async () => {
      held.get("1.1")?.();
      await Promise.resolve();
    });
    await waitFor(() => {
      expect(temperature()).toHaveTextContent("248.0 °F");
    });
    await act(async () => {
      held.get("1.05")?.();
      await Promise.resolve();
    });
    expect(temperature()).toHaveTextContent("248.0 °F");
  });

  it("shows an error and no result when the command fails, until it works again", async () => {
    const failure: CommandResult<Evaluation> = { status: "error", error: { code: "app.internal", params: {} } };
    await open(
      "reference_a",
      (evaluate) => (id, form) =>
        form.inputs.gravity?.entry.typed === "1.05" ? Promise.resolve(failure) : evaluate(id, form),
    );
    await type("Gravity", "1");
    await waitFor(() => {
      expect(temperature()).toHaveTextContent("68.0 °F");
    });
    await type("Gravity", "1.05");
    expect(await screen.findByText("Something went wrong. Try again.")).toBeInTheDocument();
    for (const each of [temperature(), extract()]) {
      expect(each).toHaveTextContent("No result");
      expect(reading(each)).not.toHaveTextContent(/\d/);
    }
    await type("Gravity", "1.1");
    await waitFor(() => {
      expect(temperature()).toHaveTextContent("248.0 °F");
    });
    expect(screen.queryByText(/went wrong/)).not.toBeInTheDocument();
  });

  it("shows an error when even the first evaluation fails", async () => {
    await open(
      "reference_b",
      () => () => Promise.resolve({ status: "error", error: { code: "app.internal", params: {} } }),
    );
    expect(await screen.findByText("Something went wrong. Try again.")).toBeInTheDocument();
    expect(screen.queryByRole("textbox")).not.toBeInTheDocument();
  });

  it("announces the results without moving focus (SPEC-0002 AC-25)", async () => {
    await open("reference_a");
    const gravity = await field("Gravity");
    gravity.focus();
    await type("Gravity", "1.140");
    const spoken = await screen.findByText(/^Test temperature: 320\.0 °F\. Warning: Gravity is outside/);
    expect(spoken).toHaveAttribute("aria-live", "polite");
    expect(spoken).toHaveTextContent("Gravity in °P: 32.2 °P.");
    expect(gravity).toHaveFocus();
    await type("Gravity", "abc");
    expect(await screen.findByText("Test temperature: Check gravity. Gravity in °P: Check gravity.")).toBe(spoken);
  });
});
