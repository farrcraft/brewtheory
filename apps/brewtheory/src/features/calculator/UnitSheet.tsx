import type { UnitOption } from "../../commands";
import { Choice, Sheet } from "../../components";
import { defaultUnitText, fieldUnitStatusText } from "../../messages";
import { useSheet } from "../../navigation";
import { preferredUnit, usePreferences } from "../../session";
import styles from "./UnitSheet.module.css";

/** The names of the sheets. An input and a result may have the same id. */
export const inputUnitSheet = (input: string) => `unit:input:${input}`;
export const resultUnitSheet = (result: string) => `unit:result:${result}`;

interface UnitSheetProps {
  /** The sheet's name. */
  name: string;
  /** The label of the field or result. */
  label: string;
  /** The code of its quantity kind. */
  kind: string;
  units: readonly UnitOption[];
  /** The code of the unit it is in. */
  chosen: string;
  /** Its value with its unit, or `null` if it has none. */
  reading: string | null;
  onChoose: (unit: string) => void;
}

/** Switches the unit of one field or result, for now or by default (SPEC-0001 R-18). */
export function UnitSheet({ name, label, kind, units, chosen, reading, onChoose }: UnitSheetProps) {
  const { isOpen, close } = useSheet(name);
  const { preferences, change } = usePreferences();
  const chosenLabel = units.find(({ unit }) => unit === chosen)?.label ?? chosen;
  const isPreferred = chosen === preferredUnit(preferences, kind);
  return (
    <Sheet open={isOpen} onClose={close} title={`Unit of ${label}`}>
      {/* On a phone the sheet covers the field, and the screen's own live region is silent behind it. */}
      <p className={styles.reading} aria-live="polite">
        {reading !== null && (
          <>
            {label}: <strong>{reading}</strong>
          </>
        )}
      </p>
      <Choice
        legend="Choose a unit"
        options={units.map(({ unit, label: text }) => ({ id: unit, label: text }))}
        value={chosen}
        onChoose={(unit) => {
          onChoose(unit);
          return Promise.resolve(null);
        }}
        status={fieldUnitStatusText(chosenLabel, kind, isPreferred)}
        actions={
          isPreferred
            ? []
            : [
                {
                  label: defaultUnitText(chosenLabel),
                  run: () => change((preferencesClient) => preferencesClient.setUnitOverride(kind, chosen)),
                },
              ]
        }
      />
    </Sheet>
  );
}
