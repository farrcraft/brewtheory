import { commands } from "../bindings/commands";
import type { CommandClient } from "./client";
import { tauriPreferences } from "./preferences/tauri";
import { tauriUnits } from "./units/tauri";

/** Calls the real Rust commands through the generated bindings. */
export const tauriClient: CommandClient = {
  kind: "tauri",
  appInfo: () => commands.appInfo(),
  preferences: tauriPreferences,
  units: tauriUnits,
};
