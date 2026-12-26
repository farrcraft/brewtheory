import { act, renderHook } from "@testing-library/react";
import { StrictMode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { lastAnswer, useLatestAnswer } from "./latest";
import type { CommandResult } from "./result";

const ERROR = { code: "app.internal", params: {} };

/** A request that the test answers when it likes. */
function request() {
  let resolve: (result: CommandResult<string>) => void = () => undefined;
  const pending = new Promise<CommandResult<string>>((done) => {
    resolve = done;
  });
  const settle = (result: CommandResult<string>) =>
    act(async () => {
      resolve(result);
      await pending;
    });
  return {
    call: () => pending,
    answer: (data: string) => settle({ status: "ok", data }),
    fail: () => settle({ status: "error", error: ERROR }),
  };
}

function start() {
  const { result, unmount } = renderHook(() => useLatestAnswer<string>(), { wrapper: StrictMode });
  const ask = () => {
    const next = request();
    act(() => {
      result.current[1](next.call);
    });
    return next;
  };
  return { ask, unmount, current: () => result.current[0] };
}

const wait = (ms: number) => {
  act(() => {
    vi.advanceTimersByTime(ms);
  });
};

beforeEach(() => {
  vi.useFakeTimers();
});
afterEach(() => {
  vi.useRealTimers();
});

describe("useLatestAnswer", () => {
  it("uses only the answer to the latest request, in whatever order they arrive", async () => {
    const { ask, current } = start();
    const [first, second] = [ask(), ask()];
    await second.answer("second");
    await first.answer("first");
    expect(current()).toEqual({ status: "answered", data: "second" });
  });

  it("never uses an earlier answer, even when it arrives first", async () => {
    const { ask, current } = start();
    const [first, second] = [ask(), ask()];
    await first.answer("first");
    expect(current()).toEqual({ status: "loading" });
    await second.fail();
    expect(current()).toEqual({ status: "failed", error: ERROR, last: null });
  });

  it("keeps the last answer for 300 ms, however often it is asked again", async () => {
    const { ask, current } = start();
    await ask().answer("old");
    ask();
    wait(200);
    const last = ask();
    wait(99);
    expect(current()).toEqual({ status: "answered", data: "old" });
    wait(1);
    expect(current()).toEqual({ status: "late", last: "old" });
    await last.answer("new");
    expect(current()).toEqual({ status: "answered", data: "new" });
    wait(1000);
    expect(current().status).toBe("answered");
  });

  it("doesn't bring an old answer back after a failure", async () => {
    const { ask, current } = start();
    await ask().answer("old");
    await ask().fail();
    ask();
    expect(current()).toMatchObject({ status: "failed" });
    expect(lastAnswer(current())).toBe("old");
    wait(300);
    expect(current()).toEqual({ status: "late", last: "old" });
  });

  it("stops waiting when the screen closes", () => {
    const { ask, unmount } = start();
    ask();
    unmount();
    expect(vi.getTimerCount()).toBe(0);
  });
});
