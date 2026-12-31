import { describe, expect, it } from "vitest";
import {
  blockedText,
  commandErrorText,
  fieldErrorText,
  kindLabel,
  missingText,
  noteText,
  rangeText,
  resultErrorText,
  systemStatusText,
  UNIT_SYSTEMS,
  warningText,
} from ".";
import { NO_FIXTURE_CODE } from "../commands";
import { mockFixtures } from "../commands/mock";
import { COMMAND_ERRORS } from "./errors";
import codes from "./fixtures/codes.json";
import { UNKNOWN_CODE_TEXT } from "./generic";

type Params = Record<string, string | number>;

const NOTHING = { inputs: [], outputs: [] };
const at = (place: string) =>
  codes.filter((entry) => entry.place === place).map(({ code, params }) => ({ code, params: params as Params }));

const calculators = mockFixtures.calculators.listCalculators.flatMap(({ ok }) =>
  (ok ?? []).flatMap((group) => group.calculators),
);

describe("every code of the core has a text", () => {
  it.each(at("field"))("field: $code", (error) => {
    const text = fieldErrorText(error, "Gravity");
    expect(text).not.toBe(UNKNOWN_CODE_TEXT);
    expect(text).toContain("Gravity");
  });

  it.each(at("result"))("result: $code", (error) => {
    expect(resultErrorText(error)).not.toBe(UNKNOWN_CODE_TEXT);
  });

  it.each(at("command"))("command: $code", ({ code }) => {
    // Several of them share the generic text, so check that each one is listed.
    expect(COMMAND_ERRORS).toHaveProperty([code]);
  });

  it.each(at("warning"))("warning: $code", (warning) => {
    expect(warningText(warning, NOTHING)).not.toBe(UNKNOWN_CODE_TEXT);
  });

  it.each(at("note"))("note: $code", ({ code }) => {
    expect(noteText(code)).not.toBeNull();
  });

  it("covers every place", () => {
    expect(new Set(codes.map(({ place }) => place))).toEqual(
      new Set(["field", "result", "command", "warning", "note"]),
    );
  });
});

describe("the unit choices", () => {
  const recorded = mockFixtures.preferences.loadPreferences.flatMap(({ ok }) => ok ?? []);

  it("name every quantity kind and unit system of the core", () => {
    const kinds = new Set(recorded.flatMap((preferences) => preferences.kinds.map(({ kind }) => kind)));
    expect(kinds.size).toBeGreaterThan(0);
    for (const kind of kinds) expect(kindLabel(kind)).not.toBe(kind);
    const systems = new Set(recorded.map(({ system }) => system));
    expect(new Set(UNIT_SYSTEMS.map(({ id }) => id))).toEqual(systems);
  });

  it("say which quantities don't follow the system", () => {
    expect(systemStatusText("us", [])).toBe("Everything is in its usual US unit.");
    expect(systemStatusText("us", ["gravity", "color"])).toBe(
      "You chose the unit for gravity and color. That stays when you switch between Metric and US.",
    );
  });
});

describe("rangeText", () => {
  it("states each limit there is", () => {
    expect(rangeText("1.000", "1.129")).toBe("1.000 to 1.129");
    expect(rangeText("0.0 °C", null)).toBe("0.0 °C or more");
    expect(rangeText(null, "40 SRM")).toBe("40 SRM or less");
    expect(rangeText(null, null)).toBe("any value");
  });
});

describe("fieldErrorText", () => {
  const outOfRange = (params: Params) => fieldErrorText({ code: "units.out_of_range", params }, "Temperature");

  it("asks for a number", () => {
    expect(fieldErrorText({ code: "units.not_a_number", params: { unit: "sg" } }, "Gravity")).toBe(
      "Enter a number for Gravity",
    );
  });

  it("states the limits as the core formats them, in the field's unit (SPEC-0002 AC-15)", () => {
    expect(outOfRange({ min: -459.67, min_display: "-459.7 °F" })).toBe("Temperature must be at least -459.7 °F.");
    expect(outOfRange({ max_display: "100,0 °C" })).toBe("Temperature must be at most 100,0 °C.");
    expect(outOfRange({ min_display: "0.0 °C", max_display: "100.0 °C" })).toBe(
      "Temperature must be between 0.0 °C and 100.0 °C.",
    );
  });

  it("never shows an unformatted limit", () => {
    expect(outOfRange({ min: -459.67 })).toBe(UNKNOWN_CODE_TEXT);
  });
});

describe("warningText", () => {
  const params = { min_display: "20.0 °C", max_display: "60.0 °C" };
  const code = "calc.outside_validated_range";
  const labels = {
    inputs: [{ id: "same", label: "Reading", help: null, kind: "temperature", units: [] }],
    outputs: [{ id: "same", label: "Answer", kind: "temperature", units: [], models: [] }],
  };

  it("names what is outside the range, and states the range", () => {
    expect(warningText({ code, params: { ...params, input: "same" } }, labels)).toBe(
      "Reading is outside 20.0 °C to 60.0 °C, the range this model was tested on.",
    );
    expect(warningText({ code, params: { ...params, output: "same" } }, labels)).toMatch(/^Answer is outside/);
    expect(warningText({ code, params }, labels)).toMatch(/^A value is outside/);
  });

  it("names the subject of every warning that the reference calculators give", () => {
    const texts = mockFixtures.calculators.evaluateCalculator.flatMap(({ args, ok }) => {
      const calculator = calculators.find(({ id }) => id === args.calculator);
      return (ok?.outputs ?? []).flatMap(({ outcome }) =>
        calculator !== undefined && outcome.state === "value"
          ? outcome.warnings.map((warning) => warningText(warning, calculator))
          : [],
      );
    });
    expect(texts.length).toBeGreaterThan(0);
    for (const text of texts) expect(text).toMatch(/^(Gravity|Test temperature) is outside/);
  });
});

describe("an unknown code", () => {
  const unknown = { code: "future.code", params: {} };

  it("shows a generic text (SPEC-0002 AC-14)", () => {
    expect(fieldErrorText(unknown, "Gravity")).toBe("This value can't be used");
    expect(resultErrorText(unknown)).toBe("This value can't be used");
    expect(warningText(unknown, NOTHING)).toBe("This value can't be used");
    expect(commandErrorText(unknown)).toBe("Something went wrong. Try again.");
    expect(noteText(unknown.code)).toBeNull();
  });
});

it("names inputs as part of a sentence", () => {
  expect(missingText(["Final Brix"])).toBe("Enter final Brix");
  expect(missingText(["OG", "pH", "Volume"])).toBe("Enter OG, pH, and volume");
  expect(blockedText(["Volume", "Gravity in °P"])).toBe("Check volume and gravity in °P");
});

it("says when the mock has no answer", () => {
  expect(commandErrorText({ code: NO_FIXTURE_CODE, params: {} })).toContain("mock");
});
