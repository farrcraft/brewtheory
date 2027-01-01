import { act, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { MOCK_CALCULATORS_KEY } from "../../commands/calculators/mock";
import { field, openCalculator, temperature, type } from "./testing";

const press = (name: string) => {
  fireEvent.click(screen.getByRole("button", { name }));
};
const undo = () => screen.queryByRole("button", { name: "Undo" });
const stored = () => JSON.parse(localStorage.getItem(MOCK_CALCULATORS_KEY) ?? "{}") as unknown;
const shows = (text: string) =>
  waitFor(() => {
    expect(temperature()).toHaveTextContent(text);
  });

afterEach(() => {
  vi.useRealTimers();
});

describe("Clear", () => {
  it("empties the inputs, and Undo brings them and the results back (SPEC-0002 AC-12)", async () => {
    await openCalculator("reference_a");
    await type("Gravity", "1.050");
    await shows("158.0 °F");
    expect(undo()).not.toBeInTheDocument();

    press("Clear");
    await shows("Enter gravity");
    expect(await field("Gravity")).toHaveValue("");
    // Its default.
    expect(await field("Volume")).toHaveValue("5.28");
    expect(screen.getByText("Inputs cleared.")).toHaveAttribute("aria-live", "polite");
    expect(stored()).toMatchObject({ reference_a: { inputs: {} } });

    press("Undo");
    await shows("158.0 °F");
    expect(await field("Gravity")).toHaveValue("1.050");
    expect(undo()).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Clear" })).toHaveFocus();
    expect(stored()).toMatchObject({ reference_a: { inputs: { gravity: { value: 1.05, unit: "sg" } } } });
  });

  it("can be undone until the next edit, however long that takes (SPEC-0002 R-14)", async () => {
    await openCalculator("reference_a");
    await type("Gravity", "1.050");
    await shows("158.0 °F");
    vi.useFakeTimers();
    press("Clear");
    await act(() => vi.advanceTimersByTimeAsync(60_000));
    expect(undo()).toBeInTheDocument();
    vi.useRealTimers();
    await type("Gravity", "1");
    expect(undo()).not.toBeInTheDocument();
    expect(screen.queryByText("Inputs cleared.")).not.toBeInTheDocument();
  });

  it("pressed twice, still brings back the inputs", async () => {
    await openCalculator("reference_a");
    await field("Gravity");
    press("Clear");
    expect(undo()).not.toBeInTheDocument();
    await type("Gravity", "1.050");
    press("Clear");
    press("Clear");
    press("Undo");
    await shows("158.0 °F");
  });

  it("also ends one-off switches, and Undo brings them back", async () => {
    await openCalculator("reference_a");
    await type("Gravity", "1.050");
    await shows("158.0 °F");
    press("SG, unit of Gravity");
    fireEvent.click(screen.getByRole("radio", { name: "°P" }));
    await screen.findByRole("button", { name: "°P, unit of Gravity", hidden: true });
    press("Close");
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    });
    press("Clear");
    expect(await screen.findByRole("button", { name: "SG, unit of Gravity" })).toBeInTheDocument();
    press("Undo");
    expect(await screen.findByRole("button", { name: "°P, unit of Gravity" })).toBeInTheDocument();
    expect(await field("Gravity")).toHaveValue("12.4");
  });
});

describe("saving", () => {
  it("restores what was stored, with its error if the limits reject it (SPEC-0002 AC-32)", async () => {
    const inputs = { gravity: { value: 1.35, unit: "sg" } };
    localStorage.setItem(MOCK_CALCULATORS_KEY, JSON.stringify({ reference_a: { inputs, models: {} } }));
    const saveCalculatorInputs = vi.fn();
    await openCalculator("reference_a", () => ({ saveCalculatorInputs }));
    expect(await field("Gravity")).toHaveValue("1.350");
    expect(await field("Gravity")).toHaveAccessibleDescription(/Gravity must be between/);
    expect(temperature()).toHaveTextContent("Check gravity");
    expect(saveCalculatorInputs).not.toHaveBeenCalled();
  });

  it("saves only the latest text if answers arrive out of order", async () => {
    const saved: unknown[] = [];
    const held = new Map<string, () => void>();
    await openCalculator("reference_a", (mock) => ({
      evaluateCalculator: async (id, form) => {
        const text = form.inputs.gravity?.entry.typed;
        if (text != null) await new Promise<void>((resolve) => held.set(text, resolve));
        return mock.evaluateCalculator(id, form);
      },
      saveCalculatorInputs: (id, inputs) => {
        saved.push(inputs);
        return mock.saveCalculatorInputs(id, inputs);
      },
    }));
    await type("Gravity", "1.0");
    await type("Gravity", "1.05");
    await act(async () => {
      held.get("1.05")?.();
      held.get("1.0")?.();
      await Promise.resolve();
    });
    await shows("158.0 °F");
    expect(saved).toEqual([{ gravity: { value: 1.05, unit: "sg" } }]);
  });

  it("says so when the inputs can't be saved, until they can", async () => {
    let works = false;
    await openCalculator("reference_a", (mock) => ({
      saveCalculatorInputs: (id, inputs) =>
        works
          ? mock.saveCalculatorInputs(id, inputs)
          : Promise.resolve({ status: "error", error: { code: "calculators.save_failed", params: {} } }),
    }));
    await type("Gravity", "1.05");
    expect(await screen.findByText(/^Couldn't save your inputs on this device/)).toBeInTheDocument();
    expect(temperature()).toHaveTextContent("158.0 °F");
    works = true;
    await type("Gravity", "1.050");
    await waitFor(() => {
      expect(screen.queryByText(/^Couldn't save/)).not.toBeInTheDocument();
    });
  });
});
