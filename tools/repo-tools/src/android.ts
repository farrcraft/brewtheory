/**
 * Android toolchain checks and the Android build wrapper (PLAN-0002 T4). The versions the build uses are pinned in the
 * generated Gradle project, and this module reads them from there, so each pin has one copy:
 * - the NDK: `ndkVersion` in `gen/android/app/build.gradle.kts`;
 * - the compile SDK: `compileSdk` in the same file;
 * - the JDK the Gradle daemon runs on: `toolchainVersion` in `gen/android/gradle/gradle-daemon-jvm.properties`.
 *
 * Tauri's CLI links the Rust library with the NDK at `NDK_HOME`. The wrapper sets it to the pinned NDK inside the SDK,
 * so a developer only needs the SDK location (`ANDROID_HOME`, or Android Studio's default). Uses only Node built-ins.
 *
 * Usage: `node tools/repo-tools/src/android.ts <tauri android args>` (run by `just build-android`).
 */
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../..");
const androidProject = path.join(root, "apps/brewtheory/src-tauri/gen/android");

export interface AndroidPins {
  ndkVersion: string;
  compileSdk: string;
  jdk: string;
}

export interface AndroidCheck {
  tool: string;
  ok: boolean;
  /** `false` makes a failed check a warning rather than an error. */
  required: boolean;
  detail: string;
}

/** Reads the pins from the app's `build.gradle.kts` and the daemon JVM properties. Throws if one is missing. */
export function parsePins(buildGradle: string, daemonJvm: string): AndroidPins {
  const ndkVersion = /^\s*ndkVersion\s*=\s*"([^"]+)"/m.exec(buildGradle)?.[1];
  const compileSdk = /^\s*compileSdk\s*=\s*(\d+)/m.exec(buildGradle)?.[1];
  const jdk = /^\s*toolchainVersion\s*=\s*(\d+)/m.exec(daemonJvm)?.[1];
  if (ndkVersion === undefined || compileSdk === undefined || jdk === undefined) {
    throw new Error("android: ndkVersion and compileSdk (build.gradle.kts) and toolchainVersion must all be set");
  }
  return { ndkVersion, compileSdk, jdk };
}

export function readPins(): AndroidPins {
  return parsePins(
    readFileSync(path.join(androidProject, "app/build.gradle.kts"), "utf8"),
    readFileSync(path.join(androidProject, "gradle/gradle-daemon-jvm.properties"), "utf8"),
  );
}

/** The major version in `java -version` output ("17.0.5" → 17, legacy "1.8.0_392" → 8), or `null`. */
export function javaMajor(versionOutput: string): number | null {
  const match = /version "(\d+)(?:\.(\d+))?/.exec(versionOutput);
  if (match?.[1] === undefined) {
    return null;
  }
  const major = Number(match[1]);
  return major === 1 && match[2] !== undefined ? Number(match[2]) : major;
}

/** `ANDROID_HOME`, then the deprecated `ANDROID_SDK_ROOT`, then Android Studio's default SDK location. */
export function sdkLocation(env: NodeJS.ProcessEnv, platform: NodeJS.Platform, home: string): string {
  const configured = env.ANDROID_HOME ?? env.ANDROID_SDK_ROOT;
  if (configured !== undefined && configured !== "") {
    return configured;
  }
  if (platform === "win32") {
    return path.join(env.LOCALAPPDATA ?? path.join(home, "AppData/Local"), "Android/Sdk");
  }
  return platform === "darwin" ? path.join(home, "Library/Android/sdk") : path.join(home, "Android/Sdk");
}

function javaVersionOutput(): string | null {
  const javaHome = process.env.JAVA_HOME;
  const java = javaHome === undefined || javaHome === "" ? "java" : path.join(javaHome, "bin", "java");
  const result = spawnSync(java, ["-version"], { encoding: "utf8" });
  return result.status === 0 ? `${result.stderr}${result.stdout}` : null;
}

/** The checks behind `doctor.ts --mobile` and `just build-android`. */
export function checkAndroid(pins: AndroidPins = readPins()): AndroidCheck[] {
  const sdk = sdkLocation(process.env, process.platform, os.homedir());
  const sdkHint = "install the Android SDK (Android Studio's SDK Manager) and set ANDROID_HOME to it";
  if (!existsSync(sdk)) {
    return [{ tool: "android-sdk", ok: false, required: true, detail: `not found at ${sdk}: ${sdkHint}` }];
  }
  const ndk = path.join(sdk, "ndk", pins.ndkVersion);
  // Newer SDK platforms install with a minor version (`android-37.0`); older ones without (`android-35`).
  const platformInstalled = [`android-${pins.compileSdk}`, `android-${pins.compileSdk}.0`].some((name) =>
    existsSync(path.join(sdk, "platforms", name)),
  );
  const javaOutput = javaVersionOutput();
  const major = javaOutput === null ? null : javaMajor(javaOutput);
  const jdkHint = `install JDK ${pins.jdk} (Gradle runs its daemon on it, whatever JAVA_HOME points at)`;
  return [
    { tool: "android-sdk", ok: true, required: true, detail: sdk },
    {
      tool: "android-ndk",
      ok: existsSync(ndk),
      required: true,
      detail: existsSync(ndk) ? ndk : `${pins.ndkVersion} missing: run \`sdkmanager "ndk;${pins.ndkVersion}"\``,
    },
    {
      tool: "android-sdk-platform",
      ok: platformInstalled,
      required: false,
      detail: platformInstalled
        ? `android-${pins.compileSdk}`
        : `android-${pins.compileSdk} missing; Gradle installs it if the SDK licenses are accepted (\`sdkmanager --licenses\`)`,
    },
    {
      tool: "java",
      ok: major !== null && major >= 17,
      required: true,
      detail:
        major === null
          ? `not found (JAVA_HOME or PATH): ${jdkHint}`
          : major >= 17
            ? `${String(major)} launches Gradle; its daemon needs JDK ${pins.jdk} installed`
            : `${String(major)}, expected 17 or later: ${jdkHint}`,
    },
  ];
}

/** The environment for Tauri's Android commands: the SDK location and the pinned NDK inside it. */
export function androidEnv(pins: AndroidPins, env: NodeJS.ProcessEnv, sdk: string): NodeJS.ProcessEnv {
  return { ...env, ANDROID_HOME: sdk, NDK_HOME: path.join(sdk, "ndk", pins.ndkVersion) };
}

function main(args: string[]): void {
  const pins = readPins();
  const failed = checkAndroid(pins).filter((check) => !check.ok && check.required);
  for (const check of failed) {
    console.error(`FAIL ${check.tool.padEnd(10)} ${check.detail}`);
  }
  if (failed.length > 0) {
    console.error("\nandroid: fix the toolchain above (see the README), then run the command again.");
    process.exitCode = 1;
    return;
  }
  const sdk = sdkLocation(process.env, process.platform, os.homedir());
  // One command string through the shell (pnpm is a .cmd shim on Windows). The arguments are the developer's own,
  // passed through from `just build-android`.
  const command = ["pnpm", "--filter", "brewtheory", "tauri", "android", ...args].join(" ");
  const result = spawnSync(command, {
    cwd: root,
    env: androidEnv(pins, process.env, sdk),
    shell: true,
    stdio: "inherit",
  });
  process.exitCode = result.status ?? 1;
}

if (process.argv[1] !== undefined && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main(process.argv.slice(2));
}
