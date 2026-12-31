import type { CalculatorGroup } from "../../commands";
import { NavRow } from "../../components";
import { ScreenHeader, useNavigation } from "../../navigation";
import styles from "./Home.module.css";

interface HomeProps {
  groups: readonly CalculatorGroup[];
  /** The app's version, if it is known. */
  version: string | null;
}

/** Every calculator, by group (SPEC-0002 R-1). */
export function Home({ groups, version }: HomeProps) {
  const { open } = useNavigation();
  return (
    <div className={styles.home}>
      <ScreenHeader opensUnits />
      {groups.map((group) => (
        <section key={group.name}>
          <h2>{group.name}</h2>
          <ul className={styles.list}>
            {group.calculators.map(({ id, name, description }) => (
              <li key={id}>
                <NavRow
                  name={name}
                  description={description}
                  onClick={() => {
                    open({ name: "calculator", id });
                  }}
                />
              </li>
            ))}
          </ul>
        </section>
      ))}
      {version !== null && <p className={styles.version}>Version {version}</p>}
    </div>
  );
}
