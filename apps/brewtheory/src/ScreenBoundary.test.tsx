import { fireEvent, render, screen } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import { NavigationProvider, useNavigation } from "./navigation";
import { ScreenBoundary } from "./ScreenBoundary";

function Screens() {
  const { screen: current } = useNavigation();
  return (
    <ScreenBoundary key={current.name}>
      {current.name === "home" ? <p>Home screen</p> : <BrokenScreen />}
    </ScreenBoundary>
  );
}

function BrokenScreen(): never {
  throw new Error("boom");
}

it("shows a message and a way home when a screen fails", async () => {
  vi.spyOn(console, "error").mockImplementation(() => undefined);
  window.history.replaceState(null, "", "/calculators/broken");
  render(
    <NavigationProvider>
      <Screens />
    </NavigationProvider>,
  );

  expect(screen.getByRole("heading", { name: "This screen didn't open" })).toBeInTheDocument();
  fireEvent.click(screen.getByRole("button", { name: "Go back" }));
  expect(await screen.findByText("Home screen")).toBeInTheDocument();
});
