import { useEffect, useState } from "react";
import { useCommands, type AppInfo } from "./commands";
import { HelloCalculator } from "./HelloCalculator";

type AppInfoState = { status: "loading" } | { status: "ready"; info: AppInfo } | { status: "error" };

export function App() {
  const commands = useCommands();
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
    return () => {
      current = false;
    };
  }, [commands]);

  return (
    <main className="app">
      {commands.kind === "mock" && (
        <p className="mock-banner" role="status">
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
      <HelloCalculator />
    </main>
  );
}
