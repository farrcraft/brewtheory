import type { Preferences } from "../../commands";
import { Choice, Message } from "../../components";
import { PREFERENCES_FAILED_TEXT, resetText, systemStatusText, UNIT_SYSTEMS } from "../../messages";
import { ScreenHeader } from "../../navigation";
import { usePreferences } from "../../session";
import { KindRow } from "./KindRow";
import styles from "./UnitsScreen.module.css";

/** The unit system, and the unit of each quantity kind (SPEC-0001 R-16, R-17). */
export function UnitsScreen() {
  const { preferences } = usePreferences();
  return (
    <div className={styles.screen}>
      <ScreenHeader title="Units" back="Back" />
      {preferences === null ? (
        <Message kind="error">{PREFERENCES_FAILED_TEXT}</Message>
      ) : (
        <UnitChoices preferences={preferences} />
      )}
    </div>
  );
}

function UnitChoices({ preferences: { system, kinds } }: { preferences: Preferences }) {
  const { change } = usePreferences();
  const overridden = kinds.filter((kind) => kind.overridden).map(({ kind }) => kind);
  const reset = { label: resetText(system), run: () => change((client) => client.resetUnitOverrides()) };
  return (
    <>
      <Choice
        legend="Unit system"
        options={UNIT_SYSTEMS}
        value={system}
        onChoose={(next) => change((client) => client.setUnitSystem(next))}
        status={systemStatusText(system, overridden)}
        actions={overridden.length > 0 ? [reset] : []}
      />
      <section>
        <h2>Unit for each quantity</h2>
        <ul className={styles.kinds}>
          {kinds.map((kind) => (
            <KindRow key={kind.kind} preference={kind} system={system} />
          ))}
        </ul>
      </section>
    </>
  );
}
