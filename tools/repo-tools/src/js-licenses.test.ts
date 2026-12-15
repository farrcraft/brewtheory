import assert from "node:assert/strict";
import { describe, test } from "node:test";
import { checkLicenses, isAllowed, type Policy } from "./js-licenses.ts";

const allow = ["MIT", "Apache-2.0", "Apache-2.0 WITH LLVM-exception"];

describe("isAllowed", () => {
  test("evaluates SPDX expressions", () => {
    assert.equal(isAllowed("MIT", allow), true);
    assert.equal(isAllowed("GPL-3.0-only", allow), false);
    assert.equal(isAllowed("(MIT OR GPL-3.0-only)", allow), true);
    assert.equal(isAllowed("MIT AND GPL-3.0-only", allow), false);
    assert.equal(isAllowed("(MIT AND Apache-2.0) OR LGPL-2.1", allow), true);
    assert.equal(isAllowed("Apache-2.0 WITH LLVM-exception", allow), true);
    assert.equal(isAllowed("MIT WITH Something-exception", allow), false);
  });

  test("rejects malformed and unknown expressions", () => {
    assert.equal(isAllowed("(MIT", allow), false);
    assert.equal(isAllowed("Unknown", allow), false);
    assert.equal(isAllowed("", allow), false);
  });
});

describe("checkLicenses", () => {
  const policy: Policy = {
    allow: ["MIT"],
    exceptions: [{ package: "data-pkg", license: "CC-BY-4.0", reason: "data only" }],
  };

  test("accepts allowed licenses and matching exceptions", () => {
    const packages = [
      { name: "a", versions: ["1.0.0"], license: "MIT" },
      { name: "data-pkg", versions: ["2.0.0"], license: "CC-BY-4.0" },
    ];
    assert.deepEqual(checkLicenses(packages, policy), []);
  });

  test("rejects a disallowed license and flags unused exceptions", () => {
    const problems = checkLicenses([{ name: "copyleft", versions: ["1.0.0"], license: "GPL-3.0-only" }], policy);
    assert.equal(problems.length, 2);
    assert.match(problems[0] ?? "", /^copyleft@1\.0\.0 uses GPL-3\.0-only, which is not allowed/);
    assert.match(problems[1] ?? "", /data-pkg \(CC-BY-4\.0\) is unused/);
  });

  test("an exception covers only the license it names", () => {
    const problems = checkLicenses(
      [
        { name: "data-pkg", versions: ["2.0.0"], license: "CC-BY-4.0" },
        { name: "data-pkg", versions: ["3.0.0"], license: "GPL-3.0-only" },
      ],
      policy,
    );
    assert.equal(problems.length, 1);
    assert.match(problems[0] ?? "", /data-pkg@3\.0\.0 uses GPL-3\.0-only/);
  });
});
