import { useCallback, useEffect, useReducer, useRef } from "react";
import type { ErrorDto } from "../bindings/commands";
import type { CommandResult } from "./result";

/** How long the last answer may stand while a newer one is on its way (PLAN-0004). */
const LATE_AFTER_MS = 300;

/**
 * The answer to the latest request. Only `answered` may be shown as the current one. After a late or failed answer, `last`
 * is an older one, for what doesn't depend on the request, such as a field's unit.
 */
export type LatestAnswer<T> =
  | { status: "loading" }
  | { status: "answered"; data: T }
  | { status: "late"; last: T | null }
  | { status: "failed"; error: ErrorDto; last: T | null };

/** The last answer that succeeded, whatever happened since. */
export function lastAnswer<T>(answer: LatestAnswer<T>): T | null {
  switch (answer.status) {
    case "loading":
      return null;
    case "answered":
      return answer.data;
    case "late":
    case "failed":
      return answer.last;
  }
}

function reduce<T>(answer: LatestAnswer<T>, event: CommandResult<T> | "late"): LatestAnswer<T> {
  if (event === "late") return { status: "late", last: lastAnswer(answer) };
  if (event.status === "ok") return { status: "answered", data: event.data };
  return { status: "failed", error: event.error, last: lastAnswer(answer) };
}

type Ask<T> = (call: () => Promise<CommandResult<T>>) => void;

/** For requests that follow typing: only the answer to the latest one counts, in whatever order they arrive (ADR-0011). */
export function useLatestAnswer<T>(): [answer: LatestAnswer<T>, ask: Ask<T>] {
  const [answer, dispatch] = useReducer(reduce<T>, { status: "loading" });
  const latest = useRef(0);
  const timer = useRef<number | null>(null);

  const stopWaiting = useCallback(() => {
    if (timer.current !== null) window.clearTimeout(timer.current);
    timer.current = null;
  }, []);

  // Stable, because effects ask too.
  const ask = useCallback<Ask<T>>(
    (call) => {
      // eslint-disable-next-line boundary/no-arithmetic -- It counts requests.
      latest.current += 1;
      const request = latest.current;
      // The wait counts from the first request without an answer, so steady typing can't keep an old answer on the screen.
      timer.current ??= window.setTimeout(() => {
        dispatch("late");
      }, LATE_AFTER_MS);
      void call().then((result) => {
        if (request !== latest.current) return;
        stopWaiting();
        dispatch(result);
      });
    },
    [stopWaiting],
  );

  useEffect(
    () => () => {
      // eslint-disable-next-line boundary/no-arithmetic -- It counts requests.
      latest.current += 1;
      stopWaiting();
    },
    [stopWaiting],
  );

  return [answer, ask];
}
