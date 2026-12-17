import { commands } from "../bindings/commands";
import type { CommandClient, CommandResult, ErrorDto } from "./client";

/**
 * The code for a failure that never reached a command or came back in an unexpected shape. It matches
 * `ErrorDto::INTERNAL` in the app crate.
 */
export const INTERNAL_ERROR_CODE = "app.internal";

function isErrorDto(value: unknown): value is ErrorDto {
  return (
    typeof value === "object" &&
    value !== null &&
    "code" in value &&
    typeof value.code === "string" &&
    "params" in value &&
    typeof value.params === "object" &&
    value.params !== null
  );
}

/**
 * Runs a command that fails with an `ErrorDto`. Anything else it throws (a rejected invocation, malformed
 * arguments) becomes the generic internal error, so the UI only ever sees coded errors.
 */
export async function toCommandResult<T>(call: () => Promise<T>): Promise<CommandResult<T>> {
  try {
    return { status: "ok", data: await call() };
  } catch (error: unknown) {
    if (isErrorDto(error)) return { status: "error", error };
    console.error("command failed", error);
    return { status: "error", error: { code: INTERNAL_ERROR_CODE, params: {} } };
  }
}

/** Calls the real Rust commands through the generated bindings. */
export const tauriClient: CommandClient = {
  kind: "tauri",
  appInfo: () => commands.appInfo(),
  convertGravity: (input, to) => toCommandResult(() => commands.convertGravity(input, to)),
};
