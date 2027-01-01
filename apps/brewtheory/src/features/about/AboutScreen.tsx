import thirdParty from "virtual:third-party";
import { ScreenHeader } from "../../navigation";
import styles from "./AboutScreen.module.css";
import { LicenseRow } from "./LicenseRow";

/** The app's version, what it does with the brewer's data, and the licenses of what it is built from (SPEC-0002 R-5). */
export function AboutScreen({ version }: { version: string | null }) {
  return (
    <div className={styles.screen}>
      <ScreenHeader title="About" back="Back" />
      <section className={styles.section}>
        {version !== null && <p className={styles.version}>Version {version}</p>}
        <p>
          BrewTheory works offline. It keeps only your unit preferences, your last inputs, and your default models. They
          stay on this device, and nothing is sent anywhere.
        </p>
      </section>
      <section className={styles.section}>
        <h2>Third-party software</h2>
        <p>
          BrewTheory is built with the work of others. Choose a name to read its license. Some of these are only used on
          some systems.
        </p>
        <ul className={styles.list}>
          {thirdParty.packages.map((each) => (
            <LicenseRow
              key={`${each.name} ${each.version ?? ""}`}
              software={each}
              texts={each.texts.map((index) => thirdParty.texts[index] ?? "")}
            />
          ))}
        </ul>
      </section>
    </div>
  );
}
