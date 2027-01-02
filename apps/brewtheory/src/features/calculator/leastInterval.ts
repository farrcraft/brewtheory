/* eslint-disable boundary/no-arithmetic -- It counts graduations and measures pixels, never a quantity. */

/** The least space between two numbers, in px. */
const MIN_GAP = 6;

/**
 * Which numbers of a scale fit beside each other: every one (1), every second (2), and so on. The interval always divides the
 * scale evenly, so both ends are kept (SPEC-0002 R-43). If nothing else fits, only the ends are.
 */
export function leastInterval(boxes: readonly { left: number; right: number }[]): number {
  const steps = boxes.length - 1;
  const fits = (interval: number) => {
    const kept = boxes.filter((_, index) => index % interval === 0);
    return kept.every(({ left }, index) => left - (kept[index - 1]?.right ?? -Infinity) >= MIN_GAP);
  };
  for (let interval = 1; interval < steps; interval += 1) {
    if (steps % interval === 0 && fits(interval)) return interval;
  }
  return Math.max(steps, 1);
}
