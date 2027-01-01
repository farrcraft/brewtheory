import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import AboutScreen from ".";
import { NavigationProvider } from "../../navigation";

vi.mock("virtual:third-party", () => ({
  default: {
    packages: [
      { name: "A font", license: "OFL-1.1", source: "https://font.example", texts: [1] },
      { name: "serde", version: "1.0.0", license: "MIT OR Apache-2.0", source: "https://serde.example", texts: [0, 2] },
    ],
    texts: ["The MIT text", "The font's text", "The Apache text"],
  },
}));

function renderAbout(version: string | null = "1.2.3") {
  render(
    <NavigationProvider>
      <AboutScreen version={version} />
    </NavigationProvider>,
  );
}

it("shows the version, what happens to the brewer's data, and the third-party software (SPEC-0002 AC-5)", () => {
  renderAbout();
  expect(screen.getByText("Version 1.2.3")).toBeInTheDocument();
  expect(
    screen.getByText(/works offline.*unit preferences.*last inputs.*default models.*nothing is sent/),
  ).toBeVisible();
  const rows = within(screen.getByRole("list")).getAllByRole("button");
  expect(rows).toHaveLength(2);
  expect(rows[0]).toHaveAccessibleName("A font");
  expect(rows[1]).toHaveAccessibleName("serde 1.0.0");
  expect(rows[1]).toHaveAccessibleDescription("MIT OR Apache-2.0");
});

it("opens every text of one license", async () => {
  renderAbout();
  fireEvent.click(screen.getByRole("button", { name: "serde 1.0.0" }));
  const sheet = within(screen.getByRole("dialog", { name: "serde 1.0.0" }));
  expect(sheet.getByText("The MIT text")).toBeInTheDocument();
  expect(sheet.getByText("The Apache text")).toBeInTheDocument();
  expect(sheet.queryByText("The font's text")).not.toBeInTheDocument();
  expect(sheet.getByText("Source: https://serde.example")).toBeInTheDocument();

  fireEvent.click(sheet.getByRole("button", { name: "Close" }));
  await waitFor(() => {
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });
  expect(screen.getByRole("button", { name: "serde 1.0.0" })).toHaveFocus();
});

it("leaves the version out if it couldn't be loaded", () => {
  renderAbout(null);
  expect(screen.queryByText(/Version/)).not.toBeInTheDocument();
});
