import { describe, expect, it } from "vitest";
import { selectCommandClient } from ".";

describe("selectCommandClient", () => {
  it("uses the real commands inside Tauri", () => {
    expect(selectCommandClient(false, true).kind).toBe("tauri");
  });

  it("uses the mock outside Tauri", () => {
    expect(selectCommandClient(false, false).kind).toBe("mock");
  });

  it("uses the mock when forced, even inside Tauri", () => {
    expect(selectCommandClient(true, true).kind).toBe("mock");
  });
});
