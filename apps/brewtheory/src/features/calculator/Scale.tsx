import type { CSSProperties } from "react";
import type { ResultScale } from "../../commands";
import styles from "./Scale.module.css";
import { ScaleNumbers } from "./ScaleNumbers";

type Marker = NonNullable<ResultScale["marker"]>;

/** Hands the core's positions to the stylesheet. React sets them through the DOM, which our security policy allows. */
const place = (positions: Record<`--${string}`, number | null>) =>
  Object.fromEntries(
    Object.entries(positions).map(([name, percent]) => [name, `${String(percent)}%`]),
  ) as CSSProperties;

/**
 * Where the result falls on a graduated track. It only draws what the core returned (SPEC-0002 R-37). Everything it shows is
 * also said in words, so screen readers skip it (R-42).
 */
export function Scale({ scale: { graduations, marker, untested } }: { scale: ResultScale }) {
  const numbers = graduations.flatMap(({ position, label }) => (label === null ? [] : [{ position, label }]));
  return (
    <div className={styles.scale} aria-hidden="true" data-scale>
      <div className={styles.track}>
        <div className={styles.bar}>
          {marker !== null && <span className={styles.liquid} style={place({ "--at": marker.position })} />}
          {untested.map(({ start, end }) => (
            <span
              className={styles.untested}
              style={place({ "--start": start, "--end": end })}
              key={start}
              data-untested
            />
          ))}
        </div>
        {graduations.map(({ position, label }) => (
          <span
            className={label === null ? styles.minor : styles.major}
            style={place({ "--at": position })}
            key={position}
          />
        ))}
        {marker !== null && (
          <span className={styles.marker} style={place({ "--at": marker.position })} data-marker={marker.place}>
            <MarkerShape place={marker.place} />
          </span>
        )}
      </div>
      {/* Other numbers have to be measured again. */}
      <ScaleNumbers numbers={numbers} place={place} key={numbers.map(({ label }) => label).join(" ")} />
    </div>
  );
}

/** A needle, or an arrowhead that points off the scale when the value is beyond its end (SPEC-0002 R-39). */
function MarkerShape({ place }: Pick<Marker, "place">) {
  if (place === "within") return <span className={styles.needle} />;
  return (
    <svg className={place === "above" ? styles.above : styles.below} viewBox="0 0 16 20">
      <path d="M2 2L14 10L2 18Z" />
    </svg>
  );
}
