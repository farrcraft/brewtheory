import { describe, expect, it } from "vitest";
import { selectCommandClient } from ".";

describe("selectCommandClient", () => {
  it("uses the real commands inside Tauri", async () => {
    expect((await selectCommandClient(false, true)).kind).toBe("tauri");
  });

  it("uses the mock outside Tauri", async () => {
    expect((await selectCommandClient(false, false)).kind).toBe("mock");
  });

  it("uses the mock when forced, even inside Tauri", async () => {
    expect((await selectCommandClient(true, true)).kind).toBe("mock");
  });
});
