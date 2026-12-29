import { render } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import type { ResultScale } from "../../commands";
import { mockFixtures } from "../../commands/mock";
import { Scale } from "./Scale";

/** The scale in a recorded answer for Reference A. */
function recorded(name: string): ResultScale {
  const scale = mockFixtures.calculators.evaluateCalculator.find((each) => each.name === name)?.ok?.outputs[0]?.scale;
  if (scale === undefined || scale === null) throw new Error(`no scale in "${name}"`);
  return scale;
}

function draw(name: string) {
  const { container } = render(<Scale scale={recorded(name)} />);
  const marker = container.querySelector<HTMLElement>("[data-marker]");
  return {
    text: [...container.querySelectorAll("[data-scale] > :last-child > *")].map(({ textContent }) => textContent),
    marker: marker && { place: marker.dataset.marker, at: marker.style.getPropertyValue("--at") },
    arrowhead: container.querySelector("svg") !== null,
    untested: container.querySelectorAll("[data-untested]").length,
  };
}

const FAHRENHEIT = ["30", "60", "90", "120", "150", "180", "210"];

describe("the scale", () => {
  it("has the core's numbers, and its marker at the core's position (SPEC-0002 AC-35)", () => {
    const { text, marker, arrowhead } = draw('US: reference_a, gravity "1.050"');
    expect(text).toEqual(FAHRENHEIT);
    expect(marker?.place).toBe("within");
    expect(marker?.at).toMatch(/^71\.1\d*%$/);
    expect(arrowhead).toBe(false);
  });

  it("keeps its numbers when the model changes, and marks what that model wasn't tested on (SPEC-0002 AC-36, AC-39)", () => {
    const { text, marker, untested } = draw('US: gentle chosen, gravity "1.050"');
    expect(text).toEqual(FAHRENHEIT);
    expect(marker?.at).toMatch(/^46\.1\d*%$/);
    expect(untested).toBe(2);
    // The recommended model's warning is about gravity, which has no place on this scale.
    expect(draw('US: reference_a, gravity "1.140"').untested).toBe(0);
  });

  it("changes its numbers with the unit (SPEC-0002 AC-37)", () => {
    expect(draw("US: result in °C").text).toEqual(["0", "20", "40", "60", "80", "100"]);
  });

  it("has an arrowhead for a value beyond an end (SPEC-0002 AC-38)", () => {
    expect(draw('US: reference_a, gravity "1.1"')).toMatchObject({
      marker: { place: "above", at: "100%" },
      arrowhead: true,
    });
    expect(draw("US: below the scale")).toMatchObject({ marker: { place: "below", at: "0%" }, arrowhead: true });
  });

  it("has no marker without a value (SPEC-0002 AC-40)", () => {
    expect(draw("US: untouched")).toMatchObject({ text: FAHRENHEIT, marker: null });
  });
});
