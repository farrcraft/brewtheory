import { commands } from "../bindings/commands";
import type { CommandClient } from "./client";

/** Calls the real Rust commands through the generated bindings. */
export const tauriClient: CommandClient = {
  kind: "tauri",
  appInfo: () => commands.appInfo(),
};
