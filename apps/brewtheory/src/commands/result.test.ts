import { describe, expect, it } from "vitest";
import { INTERNAL_ERROR_CODE, toCommandResult } from "./result";

describe("toCommandResult", () => {
  it("wraps a value", async () => {
    expect(await toCommandResult(() => Promise.resolve(3))).toEqual({ status: "ok", data: 3 });
  });

  it("passes a coded error through", async () => {
    const error = { code: "units.out_of_range", params: { actual: 1.4, unit: "sg" } };
    expect(await toCommandResult(() => Promise.reject(error as unknown as Error))).toEqual({ status: "error", error });
  });

  it("turns anything else into the generic internal error", async () => {
    for (const thrown of [new Error("ipc down"), "invalid args `input` for command `convert_quantity`", null]) {
      expect(await toCommandResult(() => Promise.reject(thrown as Error))).toEqual({
        status: "error",
        error: { code: INTERNAL_ERROR_CODE, params: {} },
      });
    }
  });
});
