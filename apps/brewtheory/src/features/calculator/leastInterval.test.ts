import { describe, expect, it } from "vitest";
import { leastInterval } from "./leastInterval";

/** Numbers of one width, centered on `steps` equal steps of a track. */
const boxes = (steps: number, track: number, width: number) =>
  Array.from({ length: steps + 1 }, (_, index) => {
    const center = (track * index) / steps;
    return { left: center - width / 2, right: center + width / 2 };
  });

describe("the numbers of a scale that fit (SPEC-0002 R-43)", () => {
  it.each([
    { steps: 6, track: 300, width: 20, interval: 1 },
    { steps: 6, track: 150, width: 20, interval: 2 },
    { steps: 6, track: 100, width: 30, interval: 3 },
    { steps: 6, track: 60, width: 30, interval: 6 },
    // Every second one would fit, but would leave out an end.
    { steps: 5, track: 100, width: 20, interval: 5 },
    { steps: 1, track: 10, width: 30, interval: 1 },
  ])("keeps every $interval of $steps steps, $width px wide on $track px", ({ steps, track, width, interval }) => {
    expect(leastInterval(boxes(steps, track, width))).toBe(interval);
  });
});
