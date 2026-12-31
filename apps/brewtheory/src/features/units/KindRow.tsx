import type { KindPreference } from "../../commands";
import { Choice, Sheet, UnitButton } from "../../components";
import { kindLabel, kindStatusText, systemUnitText } from "../../messages";
import { useSheet } from "../../navigation";
import { usePreferences } from "../../session";
import styles from "./UnitsScreen.module.css";

interface KindRowProps {
  preference: KindPreference;
  /** The code of the unit system in effect. */
  system: string;
}

/** A quantity kind and its unit, which opens a sheet with the others. A kind with one unit has nothing to choose. */
export function KindRow({ preference: { kind, unit, units, overridden }, system }: KindRowProps) {
  const { isOpen, open, close } = useSheet(`kind:${kind}`);
  const { change } = usePreferences();
  const label = kindLabel(kind);
  const unitLabel = units.find((each) => each.unit === unit)?.label ?? unit;
  const reset = { label: systemUnitText(system), run: () => change((client) => client.clearUnitOverride(kind)) };
  return (
    <li className={styles.kind}>
      <span className={styles.name}>
        {label}
        {overridden && <span className={styles.mark}>Your choice</span>}
      </span>
      {units.length > 1 ? (
        <UnitButton unit={unitLabel} of={label} onClick={open} />
      ) : (
        <span className={styles.unit}>{unitLabel}</span>
      )}
      <Sheet open={isOpen} onClose={close} title={`Unit of ${label}`}>
        <Choice
          legend="Choose a unit"
          options={units.map((each) => ({ id: each.unit, label: each.label }))}
          value={unit}
          onChoose={(next) => change((client) => client.setUnitOverride(kind, next))}
          status={kindStatusText(overridden, system)}
          actions={overridden ? [reset] : []}
        />
      </Sheet>
    </li>
  );
}
