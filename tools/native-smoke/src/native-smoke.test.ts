import assert from "node:assert/strict";
import { describe, test } from "node:test";
import { androidKeyboardProblem, statusBarBottom } from "./android.ts";
import { iosKeyboardProblem, keysOf } from "./ios.ts";
import { pageScript, webViewOf } from "./webdriver.ts";

describe("androidKeyboardProblem", () => {
  const dump = (shown: boolean, type: string) =>
    `  mInputShown=${String(shown)}\n    inputType=0x${type} imeOptions=0x12000006\n`;

  test("accepts an open decimal keyboard", () => {
    assert.equal(androidKeyboardProblem(dump(true, "2002")), null);
  });

  test("rejects a closed one, and ones without a decimal separator or with letters", () => {
    assert.match(androidKeyboardProblem(dump(false, "2002")) ?? "", /no keyboard/);
    assert.match(androidKeyboardProblem(dump(true, "2")) ?? "", /input types 2$/);
    assert.match(androidKeyboardProblem(dump(true, "a1")) ?? "", /input types a1$/);
  });
});

describe("statusBarBottom", () => {
  test("reads the status bar's frame", () => {
    const line = (type: string, bottom: number) =>
      `InsetsSource id=1 type=${type} frame=[0,0][1080,${String(bottom)}] visible=true`;
    assert.equal(statusBarBottom([line("ime", 900), line("statusBars", 142)].join("\n")), 142);
    assert.equal(statusBarBottom(line("ime", 900)), null);
  });
});

describe("the iOS keyboard", () => {
  const DIGITS = "1 2 3 4 5 6 7 8 9 0".split(" ");
  const key = (name: string) => `<XCUIElementTypeKey type="XCUIElementTypeKey" name="${name}" label="${name}"/>`;

  test("reads the keys, and nothing else", () => {
    const source = `<XCUIElementTypeKeyboard name="pad">${key("1")}${key(".")}</XCUIElementTypeKeyboard>`;
    assert.deepEqual(keysOf(source), ["1", "."]);
  });

  test("accepts digits with either separator", () => {
    for (const separator of [".", ","]) assert.equal(iosKeyboardProblem([...DIGITS, separator, "Delete"]), null);
  });

  test("rejects a closed one, and ones without a separator or with letters", () => {
    assert.match(iosKeyboardProblem([]) ?? "", /no keyboard/);
    assert.match(iosKeyboardProblem(DIGITS) ?? "", /has the keys/);
    assert.match(iosKeyboardProblem([...DIGITS, ".", "q"]) ?? "", /has the keys/);
  });
});

describe("the webview", () => {
  test("is found among the contexts", () => {
    const find = (...names: string[]) => webViewOf(["NATIVE_APP", ...names], "com.example.app");
    assert.equal(find("WEBVIEW_123.1"), "WEBVIEW_123.1");
    assert.equal(find("WEBVIEW_stetho_com.example.other", "WEBVIEW_com.example.app"), "WEBVIEW_com.example.app");
    assert.equal(find("WEBVIEW_stetho_com.example.other"), undefined);
  });

  test("gets a function with its arguments", () => {
    const script = pageScript((a: number, b: number) => a + b);
    // What WebDriver does with a script.
    // eslint-disable-next-line @typescript-eslint/no-implied-eval, @typescript-eslint/no-unsafe-call -- It is our own script.
    assert.equal(new Function(script)(1, 2), 3);
  });
});
