import { useEffect, useState } from "react";
import styles from "./App.module.css";
import { useCommands, type AppInfo } from "./commands";
import { HelloCalculator } from "./HelloCalculator";
import { deviceLocale } from "./locale";

type AppInfoState = { status: "loading" } | { status: "ready"; info: AppInfo } | { status: "error" };

type PreferencesState = "loading" | "ready" | "error";

export function App() {
  const commands = useCommands();
  const [preferences, setPreferences] = useState<PreferencesState>("loading");
  const [state, setState] = useState<AppInfoState>({ status: "loading" });

  useEffect(() => {
    let current = true;
    commands.appInfo().then(
      (info) => {
        if (current) setState({ status: "ready", info });
      },
      () => {
        if (current) setState({ status: "error" });
      },
    );
    void commands.preferences.loadPreferences(deviceLocale()).then((result) => {
      if (current) setPreferences(result.status === "ok" ? "ready" : "error");
    });
    return () => {
      current = false;
    };
  }, [commands]);

  return (
    <main className={styles.app}>
      {commands.kind === "mock" && (
        <p className={styles.mockBanner} role="status">
          Mock commands: data shown here is not from the app.
        </p>
      )}
      {state.status === "loading" && <p>Loading…</p>}
      {state.status === "error" && <p role="alert">Couldn't load the app information.</p>}
      {state.status === "ready" && (
        <>
          <h1>{state.info.name}</h1>
          <p>Version {state.info.version}</p>
        </>
      )}
      {preferences === "error" && <p role="alert">Couldn't load your unit preferences.</p>}
      {/* Numbers are formatted for the locale that loading sets. A failure leaves the defaults, which still work. */}
      {preferences !== "loading" && <HelloCalculator />}
    </main>
  );
}
