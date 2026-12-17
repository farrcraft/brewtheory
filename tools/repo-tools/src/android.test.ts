import assert from "node:assert/strict";
import path from "node:path";
import { describe, test } from "node:test";
import { androidEnv, javaMajor, parsePins, readPins, sdkLocation } from "./android.ts";

describe("parsePins", () => {
  const gradle = 'android {\n    compileSdk = 37\n    ndkVersion = "28.2.13676358"\n}\n';
  const daemon = "# comment\ntoolchainVersion=17\n";

  test("reads the NDK, compile SDK, and JDK pins", () => {
    assert.deepEqual(parsePins(gradle, daemon), { ndkVersion: "28.2.13676358", compileSdk: "37", jdk: "17" });
  });

  test("throws when a pin is missing", () => {
    assert.throws(() => parsePins(gradle.replace(/ndkVersion.*\n/, ""), daemon), /ndkVersion/);
    assert.throws(() => parsePins(gradle, "# no version\n"), /toolchainVersion/);
  });

  test("reads the committed Gradle project", () => {
    const pins = readPins();
    assert.match(pins.ndkVersion, /^\d+\.\d+\.\d+$/);
    assert.match(pins.compileSdk, /^\d+$/);
    assert.match(pins.jdk, /^\d+$/);
  });
});

describe("javaMajor", () => {
  test("parses modern and legacy version strings", () => {
    assert.equal(javaMajor('openjdk version "17.0.5" 2022-10-18'), 17);
    assert.equal(javaMajor('openjdk version "25.0.4.1" 2026-08-18 LTS'), 25);
    assert.equal(javaMajor('openjdk version "21" 2023-09-19'), 21);
    assert.equal(javaMajor('java version "1.8.0_392"'), 8);
    assert.equal(javaMajor("not java"), null);
  });
});

describe("sdkLocation", () => {
  test("prefers ANDROID_HOME, then ANDROID_SDK_ROOT", () => {
    assert.equal(sdkLocation({ ANDROID_HOME: "/a", ANDROID_SDK_ROOT: "/b" }, "linux", "/home/u"), "/a");
    assert.equal(sdkLocation({ ANDROID_SDK_ROOT: "/b" }, "linux", "/home/u"), "/b");
  });

  test("falls back to Android Studio's default per platform", () => {
    assert.equal(sdkLocation({}, "linux", "/home/u"), path.join("/home/u", "Android/Sdk"));
    assert.equal(sdkLocation({}, "darwin", "/Users/u"), path.join("/Users/u", "Library/Android/sdk"));
    assert.equal(sdkLocation({ LOCALAPPDATA: "C:/L" }, "win32", "C:/U"), path.join("C:/L", "Android/Sdk"));
    assert.equal(sdkLocation({ ANDROID_HOME: "" }, "linux", "/home/u"), path.join("/home/u", "Android/Sdk"));
  });
});

describe("androidEnv", () => {
  test("points NDK_HOME at the pinned NDK, overriding any other", () => {
    const env = androidEnv(
      { ndkVersion: "28.2.1", compileSdk: "37", jdk: "17" },
      { NDK_HOME: "/old", PATH: "p" },
      "/sdk",
    );
    assert.equal(env.NDK_HOME, path.join("/sdk", "ndk", "28.2.1"));
    assert.equal(env.ANDROID_HOME, "/sdk");
    assert.equal(env.PATH, "p");
  });
});
