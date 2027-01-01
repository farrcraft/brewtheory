import type { CalculatorGroup } from "../../commands";
import { NavRow } from "../../components";
import { ScreenHeader, useNavigation } from "../../navigation";
import styles from "./Home.module.css";

/** Every calculator, by group (SPEC-0002 R-1). */
export function Home({ groups }: { groups: readonly CalculatorGroup[] }) {
  const { open } = useNavigation();
  return (
    <div className={styles.home}>
      <ScreenHeader opens={["units", "about"]} />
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
    </div>
  );
}
