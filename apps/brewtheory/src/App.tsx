import { lazy, Suspense } from "react";
import styles from "./App.module.css";
import { useCommands, type CalculatorGroup } from "./commands";
import { Message } from "./components";
import { Home } from "./features/home";
import { NavigationProvider, useNavigation } from "./navigation";
import { ScreenBoundary } from "./ScreenBoundary";
import { CalculatorFormsProvider, PreferencesProvider, useStartup } from "./session";

const CalculatorScreen = lazy(() => import("./features/calculator"));
const UnitsScreen = lazy(() => import("./features/units"));
const AboutScreen = lazy(() => import("./features/about"));

function CurrentScreen({ groups, version }: { groups: CalculatorGroup[]; version: string | null }) {
  const { screen } = useNavigation();
  const calculator =
    screen.name === "calculator"
      ? groups.flatMap((group) => group.calculators).find(({ id }) => id === screen.id)
      : undefined;
  const shown =
    screen.name === "units" ? (
      <UnitsScreen />
    ) : screen.name === "about" ? (
      <AboutScreen version={version} />
    ) : calculator === undefined ? (
      // Also for a calculator that doesn't exist (ADR-0011 Decision 1).
      <Home groups={groups} />
    ) : (
      <CalculatorScreen calculator={calculator} />
    );
  return (
    // Not keyed: a new Suspense would show its fallback instead of keeping the old screen until the next one has loaded.
    <Suspense fallback={null}>
      <ScreenBoundary key={calculator === undefined ? screen.name : `calculator ${calculator.id}`}>
        {shown}
      </ScreenBoundary>
    </Suspense>
  );
}

export function App() {
  const { kind } = useCommands();
  const startup = useStartup();

  return (
    <main className={styles.app}>
      {kind === "mock" && (
        <p className={styles.mockBanner} role="status">
          Mock commands: data shown here is not from the app.
        </p>
      )}
      {startup.status === "ready" && (
        <>
          {startup.problems.length > 0 && (
            <div className={styles.problems} role="alert">
              {startup.problems.map((problem) => (
                <Message kind="error" key={problem}>
                  {problem}
                </Message>
              ))}
            </div>
          )}
          <CalculatorFormsProvider saved={startup.saved}>
            <PreferencesProvider initial={startup.preferences} groups={startup.groups}>
              <NavigationProvider>
                <CurrentScreen groups={startup.groups} version={startup.version} />
              </NavigationProvider>
            </PreferencesProvider>
          </CalculatorFormsProvider>
        </>
      )}
    </main>
  );
}
