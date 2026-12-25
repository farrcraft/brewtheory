import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { App } from "./App";
import { CommandsProvider, type CommandClient, type Locale } from "./commands";
import { createMockClient, mockFixtures } from "./commands/mock";

function renderWith(client: CommandClient) {
  return render(
    <CommandsProvider client={client}>
      <App />
    </CommandsProvider>,
  );
}

describe("App", () => {
  it("shows the app name and version from the command client", async () => {
    renderWith(createMockClient());

    expect(await screen.findByRole("heading", { name: mockFixtures.appInfo.name })).toBeInTheDocument();
    expect(screen.getByText(`Version ${mockFixtures.appInfo.version}`)).toBeInTheDocument();
  });

  it("flags mock data", async () => {
    renderWith(createMockClient());

    expect(await screen.findByRole("status")).toHaveTextContent("Mock commands");
  });

  it("reports a failed command", async () => {
    const failing: CommandClient = {
      ...createMockClient(),
      kind: "tauri",
      appInfo: () => Promise.reject(new Error("boom")),
    };
    renderWith(failing);

    expect(await screen.findByRole("alert")).toHaveTextContent("Couldn't load the app information.");
    expect(screen.queryByRole("status")).not.toBeInTheDocument();
  });

  it("loads the preferences with the device's locale before showing a calculator", async () => {
    const mock = createMockClient();
    const locales: Locale[] = [];
    let finish: () => void = () => undefined;
    const held = new Promise<void>((resolve) => {
      finish = resolve;
    });
    renderWith({
      ...mock,
      preferences: {
        ...mock.preferences,
        loadPreferences: async (locale) => {
          locales.push(locale);
          await held;
          return mock.preferences.loadPreferences(locale);
        },
      },
    });

    await screen.findByRole("heading", { name: mockFixtures.appInfo.name });
    expect(locales).toEqual([{ decimalSeparator: ".", language: "en-US" }]);
    expect(screen.queryByRole("region")).not.toBeInTheDocument();
    finish();
    expect(await screen.findByRole("region", { name: "Gravity to °Plato" })).toBeInTheDocument();
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  it("keeps working when the preferences can't be loaded", async () => {
    const mock = createMockClient();
    renderWith({
      ...mock,
      preferences: {
        ...mock.preferences,
        loadPreferences: () => Promise.resolve({ status: "error", error: { code: "app.internal", params: {} } }),
      },
    });

    expect(await screen.findByRole("alert")).toHaveTextContent("Couldn't load your unit preferences.");
    expect(screen.getByRole("region", { name: "Gravity to °Plato" })).toBeInTheDocument();
  });
});
