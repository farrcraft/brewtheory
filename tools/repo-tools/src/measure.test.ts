import assert from "node:assert/strict";
import { describe, test } from "node:test";
import { initialAssets, median, parseAmStartTotalTime, parseIosReadyTime, parseLogcatStart } from "./measure.ts";

describe("median", () => {
  test("takes the middle value, or the mean of the two middle values", () => {
    assert.equal(median([3, 1, 2]), 2);
    assert.equal(median([4, 1, 3, 2]), 2.5);
    assert.ok(Number.isNaN(median([])));
  });
});

describe("initialAssets", () => {
  test("lists module scripts, module preloads, and stylesheets, in order", () => {
    const html = `<head>
    <meta charset="UTF-8" />
    <link rel="icon" href="/favicon.svg" />
    <script type="module" crossorigin src="/assets/index-DA-zHuP2.js"></script>
    <link rel="modulepreload" crossorigin href="/assets/vendor-abc.js">
    <link rel="stylesheet" crossorigin href="/assets/index-DsICV3fI.css">
    <script src="/legacy.js"></script>
  </head>`;
    assert.deepEqual(initialAssets(html), [
      "/assets/index-DA-zHuP2.js",
      "/assets/vendor-abc.js",
      "/assets/index-DsICV3fI.css",
    ]);
  });
});

describe("parseAmStartTotalTime", () => {
  test("reads TotalTime", () => {
    const out =
      "Starting: Intent { cmp=com.farrcraft.brewtheory/.MainActivity }\nStatus: ok\nLaunchState: COLD\nTotalTime: 2478\nWaitTime: 2496\nComplete\n";
    assert.equal(parseAmStartTotalTime(out), 2478);
    assert.equal(parseAmStartTotalTime("Error: Activity not started"), null);
  });
});

describe("parseLogcatStart", () => {
  test("finds the app's START line and the ready line", () => {
    const logcat = [
      "--------- beginning of main",
      "1766271632.500   557  2308 I ActivityTaskManager: START u0 {cmp=com.other/.Main} result code=0",
      "1766271632.615   557  2308 I ActivityTaskManager: START u0 {flg=0x10000000 cmp=com.farrcraft.brewtheory/.MainActivity} with LAUNCH_SINGLE_TASK",
      "1766271637.488  2465  2555 I RustStdoutStderr: brewtheory: ui-ready",
      "1766271638.000  2465  2555 I RustStdoutStderr: brewtheory: ui-ready",
    ].join("\n");
    assert.deepEqual(parseLogcatStart(logcat), { start: 1766271632.615, ready: 1766271637.488 });
  });

  test("is null for what it hasn't seen yet", () => {
    assert.deepEqual(parseLogcatStart("--------- beginning of main\n"), { start: null, ready: null });
  });
});

describe("parseIosReadyTime", () => {
  test("reads the local time of the ready line, skipping the predicate echo", () => {
    const out = [
      'Filtering the log data using "eventMessage CONTAINS "brewtheory: ui-ready""',
      "Timestamp               Ty Process[PID:TID]",
      "2026-12-20 23:03:41.002 Df BrewTheory[14149:c5ea] [com.farrcraft.brewtheory:app] [stdout] brewtheory: ui-ready",
    ].join("\n");
    assert.deepEqual(parseIosReadyTime(out), new Date(2026, 11, 20, 23, 3, 41, 2));
    assert.equal(parseIosReadyTime(out.split("\n").slice(0, 2).join("\n")), null);
  });
});
