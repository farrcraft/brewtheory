import assert from "node:assert/strict";
import { describe, test } from "node:test";
import { iosRuntimes, unsupportedPlatform, xcodeVersion } from "./ios.ts";

describe("unsupportedPlatform", () => {
  test("allows macOS only", () => {
    assert.equal(unsupportedPlatform("darwin"), null);
    assert.match(unsupportedPlatform("win32") ?? "", /need macOS.*win32/);
    assert.match(unsupportedPlatform("linux") ?? "", /need macOS.*linux/);
  });
});

describe("xcodeVersion", () => {
  test("reads the version from xcodebuild output", () => {
    assert.equal(xcodeVersion("Xcode 27.2\nBuild version 27B52"), "27.2");
    assert.equal(xcodeVersion("Xcode 16\nBuild version 16A242d"), "16");
  });

  test("returns null without Xcode", () => {
    assert.equal(xcodeVersion("xcode-select: error: tool 'xcodebuild' requires Xcode"), null);
  });
});

describe("iosRuntimes", () => {
  test("lists the iOS runtimes and skips the others", () => {
    const output = [
      "== Runtimes ==",
      "iOS 27.2 (27.2 - 24B8117) - com.apple.CoreSimulator.SimRuntime.iOS-27-2",
      "iOS 27.2 (27.2 - 24B91016s) - com.apple.CoreSimulator.SimRuntime.iOS-27-2-iPhone19-4",
      "iOS 26.4 (26.4 - 23E244) - com.apple.CoreSimulator.SimRuntime.iOS-26-4",
      "watchOS 27.2 (27.2 - 24S200) - com.apple.CoreSimulator.SimRuntime.watchOS-27-2",
    ].join("\n");
    assert.deepEqual(iosRuntimes(output), ["27.2", "26.4"]);
    assert.deepEqual(iosRuntimes("== Runtimes ==\n"), []);
  });
});
