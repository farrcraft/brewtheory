import type { ErrorDto } from "../commands";

/** The parameter `name` of an error or warning if it is text, or else `null`. Numbers are never shown: the core formats them. */
export function textParam(params: ErrorDto["params"], name: string): string | null {
  const value = params[name];
  return typeof value === "string" ? value : null;
}
