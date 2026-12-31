import { useId, useLayoutEffect, useRef } from "react";
import { WarningIcon } from "../../components";
import { DetailButton } from "./DetailButton";
import styles from "./Plate.module.css";
import { ResultUnit } from "./ResultUnit";
import { Scale } from "./Scale";
import type { ShownResult } from "./shown";

/** Tells CSS how much of the screen area the plate covers, so that a field with focus is never scrolled under it. */
function usePlateHeight() {
  const area = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const element = area.current;
    if (element === null) return;
    const { style } = document.body;
    const observer = new ResizeObserver(() => {
      style.setProperty("--plate-height", `${String(element.offsetHeight)}px`);
    });
    observer.observe(element);
    return () => {
      observer.disconnect();
      style.removeProperty("--plate-height");
    };
  }, []);
  return area;
}

/** The primary result, on the screen's one plate. On a phone it stays in view while the inputs scroll (SPEC-0002 R-26). */
export function Plate({ result }: { result: ShownResult }) {
  const { id, label, model, shown, scale } = result;
  const area = usePlateHeight();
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
