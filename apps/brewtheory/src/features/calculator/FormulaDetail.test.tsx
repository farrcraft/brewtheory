import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeAll, describe, expect, it, vi } from "vitest";
import type { CommandClient } from "../../commands";
import { NavigationProvider } from "../../navigation";
import { extract, field, openCalculator, temperature, type } from "./testing";
import { DetailButton } from "./DetailButton";
import { FormulaDetail } from "./FormulaDetail";

// jsdom has no modal dialogs. e2e/formula.spec.ts tests the real ones.
beforeAll(() => {
  HTMLDialogElement.prototype.showModal = function () {
    this.open = true;
  };
  HTMLDialogElement.prototype.close = function () {
    this.open = false;
  };
});

const press = (name: string) => fireEvent.click(screen.getByRole("button", { name }));
const sheet = () => screen.getByRole("dialog", { name: "How is this calculated?" });
const model = (name: string) => within(sheet()).getByRole("radio", { name });
const section = (title: string) => within(sheet()).getByRole("heading", { name: title }).parentElement;

/** Opens the formula detail of a result of Reference A. */
async function openDetail(
  result: string,
  gravity: string,
  replace?: (mock: CommandClient["calculators"]) => Partial<CommandClient["calculators"]>,
) {
  await openCalculator("reference_a", replace);
  await type("Gravity", gravity);
  await waitFor(() => {
    expect(extract()).toHaveTextContent(/\d °P/);
  });
  press(`How is this calculated? ${result}`);
}

describe("the formula detail", () => {
  it("shows the formula, its variables, its source, its range, and the warnings (SPEC-0002 AC-10)", async () => {
    await openDetail("Test temperature", "1.140");
    expect(section("Formula")).toHaveTextContent("T = V + 1000 × (SG − 1)");
    expect(section("Formula")).toHaveTextContent("VVolume, in L");
    expect(section("Formula")).toHaveTextContent("SGSpecific gravity, in SG");
    expect(section("Model")).toHaveTextContent("Steep test model");
    expect(section("Source")).toHaveTextContent("Made up for testing BrewTheory.");
    expect(section("Valid for")).toHaveTextContent("Gravity: 1.000 to 1.129");
    expect(sheet()).toHaveTextContent("Test temperature: 320.0 °F");
    expect(within(sheet()).getByRole("img", { name: "Warning" })).toBeInTheDocument();
    expect(sheet()).toHaveTextContent("Gravity is outside 1.000 to 1.129");
  });

  it("leaves the calculator unchanged when it closes (SPEC-0002 AC-10)", async () => {
    await openDetail("Test temperature", "1.050");
    press("Close");
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    });
    expect(await field("Gravity")).toHaveValue("1.050");
    expect(temperature()).toHaveTextContent("158.0 °F");
  });

  it("shows a conversion's source, range, and notes (SPEC-0002 AC-11, AC-18, SPEC-0001 AC-17)", async () => {
    await openDetail("Gravity in °P", "1.050");
    expect(section("Model")).toHaveTextContent("Buhl cubic");
    expect(section("Source")).toHaveTextContent(/Buhl.*2023/);
    expect(section("Valid for")).toHaveTextContent("Gravity: 1.000 to 1.129");
    expect(section("Notes")).toHaveTextContent("apparent extract");
    expect(within(sheet()).queryByRole("heading", { name: "Formula" })).not.toBeInTheDocument();
    expect(within(sheet()).queryByRole("radio")).not.toBeInTheDocument();
  });

  it("offers no choice for a formula with one model (SPEC-0002 AC-18)", async () => {
    await openCalculator("reference_b");
    await field("Gravity");
    press("How is this calculated? Gravity in °P");
    expect(section("Formula")).toHaveTextContent("E = ");
    expect(within(sheet()).queryByRole("radio")).not.toBeInTheDocument();
    expect(sheet()).not.toHaveTextContent("recommended");
  });

  it("says that a conversion is exact when it has no model", () => {
    const shown = { kind: "value", number: "5.28", unit: "gal", warnings: [] } as const;
    const result = { id: "volume", label: "Volume", model: null, shown: { ...shown, warnings: [] }, scale: null };
    render(
      <NavigationProvider>
        <DetailButton result="volume" label="Volume" />
        <FormulaDetail result={result} inputs={[]} />
      </NavigationProvider>,
    );
    press("How is this calculated? Volume");
    expect(sheet()).toHaveTextContent("This is an exact conversion");
  });
});

describe("the choice of a model", () => {
  it("updates the result, its model, and the formula (SPEC-0002 AC-17)", async () => {
    await openDetail("Test temperature", "1.050");
    expect(model("Steep test model")).toBeChecked();
    expect(sheet()).toHaveTextContent("This is the recommended model.");
    fireEvent.click(model("Gentle test model"));
    expect(model("Gentle test model")).toBeChecked();
    await waitFor(() => {
      expect(section("Formula")).toHaveTextContent("T = V + 500 × (SG − 1)");
    });
    expect(section("Valid for")).toHaveTextContent("Test temperature: 68.0 °F to 140.0 °F");
    expect(sheet()).toHaveTextContent("Test temperature: 113.0 °F");
    expect(sheet()).toHaveTextContent("for the current calculation only");
    expect(temperature()).toHaveTextContent("113.0 °F");
    expect(temperature()).toHaveTextContent("Model: Gentle test model");
  });

  it("can become the brewer's default, and be reset (SPEC-0002 AC-33)", async () => {
    await openDetail("Test temperature", "1.050");
    expect(screen.queryByRole("button", { name: /default|recommended/ })).not.toBeInTheDocument();
    fireEvent.click(model("Gentle test model"));
    press("Use this model by default");
    expect(await screen.findByText("This is your default model.")).toHaveFocus();
    expect(screen.queryByRole("button", { name: "Use this model by default" })).not.toBeInTheDocument();

    // The recommended one for once. The default stays.
    fireEvent.click(model("Steep test model"));
    expect(
      await screen.findByText("This is the recommended model. Your default is Gentle test model."),
    ).toBeInTheDocument();
    fireEvent.click(model("Gentle test model"));

    press("Reset to recommended model");
    expect(await screen.findByText("This is the recommended model.")).toHaveFocus();
    expect(model("Steep test model")).toBeChecked();
    expect(screen.queryByRole("button", { name: "Reset to recommended model" })).not.toBeInTheDocument();
    expect(temperature()).toHaveTextContent("158.0 °F");
  });

  it("stays for now if it can't be saved as the default, and says so", async () => {
    await openDetail("Test temperature", "1.050", () => ({
      setDefaultModel: () =>
        Promise.resolve({ status: "error", error: { code: "calculators.save_failed", params: {} } }),
    }));
    fireEvent.click(model("Gentle test model"));
    press("Use this model by default");
    expect(await screen.findByText("Couldn't save this on your device.")).toBeInTheDocument();
    expect(model("Gentle test model")).toBeChecked();
    expect(temperature()).toHaveTextContent("113.0 °F");
    expect(screen.getByRole("button", { name: "Use this model by default" })).toBeInTheDocument();
  });

  it("keeps a choice made while the default is being saved", async () => {
    let finish: () => void = () => undefined;
    const waiting = new Promise<void>((resolve) => {
      finish = resolve;
    });
    const evaluated = vi.fn();
    await openDetail("Test temperature", "1.050", (mock) => ({
      setDefaultModel: async (...args) => {
        await waiting;
        return mock.setDefaultModel(...args);
      },
      evaluateCalculator: (id, form) => {
        evaluated(form.outputs.temperature?.model);
        return mock.evaluateCalculator(id, form);
      },
    }));
    fireEvent.click(model("Gentle test model"));
    press("Use this model by default");
    fireEvent.click(model("Steep test model"));
    await act(async () => {
      finish();
      await waiting;
    });
    expect(await screen.findByText(/Your default is Gentle test model/)).toBeInTheDocument();
    expect(evaluated).toHaveBeenLastCalledWith("steep");
    expect(temperature()).toHaveTextContent("158.0 °F");
  });
});
