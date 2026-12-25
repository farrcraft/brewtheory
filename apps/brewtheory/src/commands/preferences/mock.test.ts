import { describe, expect, it } from "vitest";
import { NO_FIXTURE_CODE, type MockSession } from "../fixture";
import type { CommandResult } from "../result";
import type { Preferences, PreferencesClient } from "./client";
import { createMockPreferences, MOCK_STORAGE_KEY, preferencesFixtures } from "./mock";

const US = { decimalSeparator: ".", language: "en-US" };

/** A client on the browser's storage, as after a page load. */
const start = () =>
  createMockPreferences(preferencesFixtures, { decimalSeparator: ".", preferences: null, calculators: null });

function preferencesOf(result: CommandResult<Preferences>): Preferences {
  if (result.status === "error") throw new Error(result.error.code);
  return result.data;
}

const kindOf = (result: CommandResult<Preferences>, kind: string) =>
  preferencesOf(result).kinds.find((k) => k.kind === kind);

describe("createMockPreferences", () => {
  it.each(preferencesFixtures.loadPreferences)("answers loadPreferences from its fixture: $name", async (fixture) => {
    if (fixture.before !== null) localStorage.setItem(MOCK_STORAGE_KEY, JSON.stringify(fixture.before));
    expect(await start().loadPreferences(fixture.args.locale)).toEqual({ status: "ok", data: fixture.ok });
  });

  it("stores nothing on a first launch", async () => {
    await start().loadPreferences(US);
    expect(localStorage.getItem(MOCK_STORAGE_KEY)).toBeNull();
  });

  it("keeps changes across a restart", async () => {
    const client = start();
    await client.loadPreferences(US);
    const changed = await client.setUnitOverride("gravity", "plato");
    expect(kindOf(changed, "gravity")).toMatchObject({ unit: "plato", overridden: true });

    expect(await start().loadPreferences(US)).toEqual(changed);
  });

  it("follows a sequence of changes", async () => {
    const client = start();
    const first = await client.loadPreferences(US);
    await client.setUnitOverride("gravity", "plato");
    const metric = await client.setUnitSystem("metric");
    expect(preferencesOf(metric).system).toBe("metric");
    expect(kindOf(metric, "volume_large")).toMatchObject({ unit: "l", overridden: false });
    expect(kindOf(metric, "gravity")).toMatchObject({ unit: "plato", overridden: true });
    await client.setUnitSystem("us");
    expect(await client.clearUnitOverride("gravity")).toEqual(first);
    await client.setUnitOverride("gravity", "plato");
    expect(await client.resetUnitOverrides()).toEqual(first);
  });

  it("leaves the preferences unchanged after an error", async () => {
    const client = start();
    await client.loadPreferences(US);
    expect(await client.setUnitOverride("gravity", "SRM")).toMatchObject({
      error: { code: "units.unit_not_allowed" },
    });
    expect(localStorage.getItem(MOCK_STORAGE_KEY)).toBeNull();
    expect(kindOf(await client.setUnitOverride("gravity", "plato"), "gravity")).toMatchObject({ unit: "plato" });
  });

  it("sets the session's locale and preferences", async () => {
    const session: MockSession = { decimalSeparator: ".", preferences: null, calculators: null };
    await createMockPreferences(preferencesFixtures, session).loadPreferences({
      decimalSeparator: ",",
      language: "de-DE",
    });
    expect(session).toMatchObject({ decimalSeparator: ",", preferences: { system: "metric" } });
  });

  it("reports calls it has no fixture for", async () => {
    const calls: ((client: PreferencesClient) => Promise<unknown>)[] = [
      (client) => client.loadPreferences({ decimalSeparator: ".", language: "xx" }),
      // Nothing is loaded yet, so there is no document to change.
      (client) => client.resetUnitOverrides(),
    ];
    for (const call of calls) {
      expect(await call(start())).toMatchObject({ error: { code: NO_FIXTURE_CODE } });
    }
  });
});
