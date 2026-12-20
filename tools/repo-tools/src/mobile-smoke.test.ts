import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import path from "node:path";
import { describe, test } from "node:test";
import { fileURLToPath } from "node:url";
import { UI_READY_MARKER, androidUiReady, findSimulator, parsePidof, parseSimctlLaunch } from "./mobile-smoke.ts";

describe("UI_READY_MARKER", () => {
  test("matches the line the app crate prints", () => {
    const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../..");
    const commands = readFileSync(path.join(root, "apps/brewtheory/src-tauri/src/commands.rs"), "utf8");
    assert.ok(commands.includes(`const UI_READY_MARKER: &str = "${UI_READY_MARKER}";`));
  });
});

describe("androidUiReady", () => {
  test("is true once the version line is in the UI hierarchy", () => {
    const dump = '<node text="BrewTheory" /><node text="Version 0.0.0" /><node text="Gravity to °Plato" />';
    assert.equal(androidUiReady(dump), true);
  });

  test("is false while the UI is loading or blank", () => {
    assert.equal(androidUiReady('<node text="" /><node text="Loading…" />'), false);
    assert.equal(androidUiReady(""), false);
  });
});

describe("parsePidof", () => {
  test("reads the process id", () => {
    assert.equal(parsePidof("6181\r\n"), 6181);
  });

  test("returns null when the app isn't running", () => {
    assert.equal(parsePidof(""), null);
    assert.equal(parsePidof("\n"), null);
  });
});

describe("parseSimctlLaunch", () => {
  test("reads the process id", () => {
    assert.equal(parseSimctlLaunch("com.farrcraft.brewtheory: 41234\n"), 41234);
  });

  test("returns null without one", () => {
    assert.equal(parseSimctlLaunch("An error was encountered processing the command"), null);
  });
});

describe("findSimulator", () => {
  const list = JSON.stringify({
    devices: {
      "com.apple.CoreSimulator.SimRuntime.iOS-26-4": [
        { name: "iPhone 17", udid: "OLD-17", isAvailable: true },
        { name: "iPhone 16", udid: "OLD-16", isAvailable: true },
      ],
      "com.apple.CoreSimulator.SimRuntime.iOS-27-2": [
        { name: "iPhone 17", udid: "NEW-17", isAvailable: true },
        { name: "iPhone 16", udid: "NEW-16", isAvailable: false },
      ],
      "com.apple.CoreSimulator.SimRuntime.watchOS-12-0": [{ name: "iPhone 17", udid: "WATCH", isAvailable: true }],
    },
  });

  test("picks the device on the newest iOS runtime", () => {
    assert.equal(findSimulator(list, "iPhone 17"), "NEW-17");
  });

  test("skips unavailable devices", () => {
    assert.equal(findSimulator(list, "iPhone 16"), "OLD-16");
  });

  test("returns null for an unknown name", () => {
    assert.equal(findSimulator(list, "iPad Pro"), null);
  });
});
