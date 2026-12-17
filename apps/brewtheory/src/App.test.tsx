import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { App } from "./App";
import { CommandsProvider, createMockClient, mockFixtures, type CommandClient } from "./commands";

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
});
