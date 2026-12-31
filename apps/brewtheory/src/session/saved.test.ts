import { describe, expect, it, vi } from "vitest";
import type { CommandResult, SavedInputs } from "../commands";
import { mockFixtures } from "../commands/mock";
import { createInputsSaver, inputsToSave, restoredForm } from "./saved";

const gravity = (value: number): SavedInputs => ({ gravity: { value, unit: "sg" } });
const OK: CommandResult<null> = { status: "ok", data: null };
const FAILED: CommandResult<null> = { status: "error", error: { code: "calculators.save_failed", params: {} } };

describe("inputsToSave and restoredForm", () => {
  const saved = (name: string) => {
    const fixture = mockFixtures.calculators.evaluateCalculator.find((each) => each.name === `US: ${name}`);
    if (fixture?.ok === undefined) throw new Error(`no fixture ${name}`);
    return inputsToSave(fixture.args.form, fixture.ok);
  };

  it("saves what was entered, also if it is out of range, and leaves out what wasn't touched", () => {
    expect(saved("untouched")).toEqual({});
    expect(saved('reference_a, gravity "1.050"')).toEqual(gravity(1.05));
    expect(saved('reference_a, gravity "1.350"')).toEqual(gravity(1.35));
  });

  it("saves a switched field in the unit it was entered in", () => {
    expect(saved("gravity switched to °P")).toEqual(gravity(1.05));
  });

  it("saves a text that isn't a number as an empty field", () => {
    expect(saved("not a number")).toEqual({ gravity: null });
  });

  it("restores a quantity for the core to show, and an emptied field as empty", () => {
    expect(restoredForm({ ...gravity(1.05), volume: null })).toEqual({
      inputs: { gravity: { entry: { held: { value: 1.05, unit: "sg" } } }, volume: { entry: { typed: "" } } },
      outputs: {},
    });
  });
});

describe("createInputsSaver", () => {
  /** A saver whose saves end when the test says so. */
  function start(stored: Record<string, SavedInputs> = {}) {
    const ends: ((result: CommandResult<null>) => void)[] = [];
    const save = vi.fn<(calculator: string, inputs: SavedInputs) => Promise<CommandResult<null>>>(
      () =>
        new Promise((resolve) => {
          ends.push(resolve);
        }),
    );
    const onFailure = vi.fn();
    const end = async (result = OK) => {
      ends.shift()?.(result);
      await new Promise((resolve) => setTimeout(resolve));
    };
    return { put: createInputsSaver(save, stored, onFailure), save, onFailure, end };
  }

  it("runs one save at a time, and then only the latest inputs of each calculator", async () => {
    const { put, save, end } = start();
    put("a", gravity(1));
    put("a", gravity(1.05));
    put("b", gravity(1.01));
    put("a", gravity(1.06));
    expect(save.mock.calls).toEqual([["a", gravity(1)]]);
    await end();
    await end();
    await end();
    expect(save.mock.calls.slice(1)).toEqual([
      ["a", gravity(1.06)],
      ["b", gravity(1.01)],
    ]);
  });

  it("doesn't save what is saved already", async () => {
    const { put, save, end } = start({ a: { ...gravity(1.05), volume: null } });
    put("a", { volume: null, ...gravity(1.05) });
    put("b", {});
    expect(save).not.toHaveBeenCalled();
    put("a", {});
    await end();
    put("a", {});
    expect(save.mock.calls).toEqual([["a", {}]]);
  });

  it("says when a save has failed, and tries the same inputs again", async () => {
    const { put, save, onFailure, end } = start();
    put("a", {});
    put("a", gravity(1.05));
    await end(FAILED);
    expect(onFailure).toHaveBeenLastCalledWith(true);
    put("a", gravity(1.05));
    await end();
    expect(save).toHaveBeenCalledTimes(2);
    expect(onFailure).toHaveBeenLastCalledWith(false);
  });
});
