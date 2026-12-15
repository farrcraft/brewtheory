import { createContext, useContext, type ReactNode } from "react";
import type { CommandClient } from "./client";

const CommandsContext = createContext<CommandClient | null>(null);

export function CommandsProvider({ client, children }: { client: CommandClient; children: ReactNode }) {
  return <CommandsContext value={client}>{children}</CommandsContext>;
}

/** The command client for this app. Components call Rust only through it. */
export function useCommands(): CommandClient {
  const client = useContext(CommandsContext);
  if (client === null) {
    throw new Error("useCommands must be used inside <CommandsProvider>");
  }
  return client;
}
