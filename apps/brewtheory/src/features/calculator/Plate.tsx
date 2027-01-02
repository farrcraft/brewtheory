import { useId, useLayoutEffect, useRef } from "react";
import { WarningIcon } from "../../components";
import { DetailButton } from "./DetailButton";
import styles from "./Plate.module.css";
import { ResultUnit } from "./ResultUnit";
import { Scale } from "./Scale";
import type { ShownResult } from "./shown";

/**
 * Lets the plate stick only while it leaves half of the screen area to the rest. With large text it can be higher than a phone
 * in landscape, and nothing under it could be reached (SPEC-0002 R-28, R-29). Also tells CSS how much it covers while it
 * sticks, so that a field with focus is never scrolled under it.
 */
function useStickyPlate() {
  const area = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const element = area.current;
    if (element === null) return;
    const { body } = document;
    const { style } = body;
    const observer = new ResizeObserver(() => {
      const height = element.offsetHeight;
      // eslint-disable-next-line boundary/no-arithmetic -- It compares heights in pixels.
      const sticks = height * 2 <= body.clientHeight;
      element.toggleAttribute("data-sticks", sticks);
      style.setProperty("--plate-height", `${String(sticks ? height : 0)}px`);
    });
    // The area gets lower when the keyboard opens.
    for (const each of [element, body]) observer.observe(each);
    return () => {
      observer.disconnect();
      style.removeProperty("--plate-height");
    };
  }, []);
  return area;
}

/** The primary result, on the screen's one plate. On a phone it stays in view while the inputs scroll, if it fits (SPEC-0002 R-26). */
export function Plate({ result }: { result: ShownResult }) {
  const { id, label, model, shown, scale } = result;
  const area = useStickyPlate();
  const labelId = useId();
  return (
    <div className={styles.area} ref={area}>
      <div className={styles.plate} role="group" aria-labelledby={labelId}>
        <div className={styles.top}>
          <h2 className={styles.label} id={labelId}>
            {label}
          </h2>
          {/* The warning itself is below, and may have scrolled away. */}
          {shown.kind === "value" && shown.warnings.length > 0 && <WarningIcon />}
        </div>
        <p className={styles.reading} data-primary-result={shown.kind}>
          {shown.kind === "value" ? (
            <span className={styles.number}>{shown.number}</span>
          ) : (
            <span className={styles.text}>{shown.text}</span>
          )}{" "}
          <ResultUnit result={result} className={styles.unit} onPlate />
        </p>
        {scale !== null && <Scale scale={scale} />}
        <div className={styles.foot}>
          {model !== null && <p className={styles.model}>Model: {model.name}</p>}
          <div className={styles.detail}>
            <DetailButton result={id} label={label} onPlate />
          </div>
        </div>
      </div>
    </div>
  );
}
