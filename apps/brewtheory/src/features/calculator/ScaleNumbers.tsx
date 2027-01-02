import { useLayoutEffect, useRef, type CSSProperties } from "react";
import { leastInterval } from "./leastInterval";
import styles from "./Scale.module.css";

/** Leaves out numbers that would touch. It sets attributes itself, so that no frame shows them overlapping. */
function useFittingNumbers() {
  const row = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const element = row.current;
    if (element === null) return;
    const numbers = [...element.children];
    const observer = new ResizeObserver(() => {
      const interval = leastInterval(numbers.map((number) => number.getBoundingClientRect()));
      // eslint-disable-next-line boundary/no-arithmetic -- It counts numbers.
      numbers.forEach((number, index) => number.toggleAttribute("data-left-out", index % interval !== 0));
    });
    // The row follows the width of the plate, and the numbers follow the text size and the font.
    for (const each of [element, ...numbers]) observer.observe(each);
    return () => {
      observer.disconnect();
    };
  }, []);
  return row;
}

/** The numbers under the graduations: all of them, or fewer when space is short (SPEC-0002 R-43). */
export function ScaleNumbers({
  numbers,
  place,
}: {
  numbers: { position: number | null; label: string }[];
  place: (positions: { "--at": number | null }) => CSSProperties;
}) {
  return (
    <div className={styles.numbers} ref={useFittingNumbers()}>
      {numbers.map(({ position, label }) => (
        <span className={styles.number} style={place({ "--at": position })} key={label}>
          {label}
        </span>
      ))}
    </div>
  );
}
