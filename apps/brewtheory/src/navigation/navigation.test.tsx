import { act, fireEvent, render, screen as page, waitFor } from "@testing-library/react";
import { StrictMode } from "react";
import { describe, expect, it, vi } from "vitest";
import { NavigationProvider, ScreenHeader, useNavigation, useSheet, type Screen } from ".";
import { pathOf, screenAt } from "./screen";

describe("paths", () => {
  it("lead back to their screen", () => {
    const screens: Screen[] = [
      { name: "home" },
      { name: "calculator", id: "reference_a" },
      { name: "calculator", id: "a/b ü%" },
      { name: "units" },
      { name: "about" },
    ];
    for (const screen of screens) {
      expect(screenAt(pathOf(screen))).toEqual(screen);
    }
  });

  it("show home if they are unknown", () => {
    for (const path of ["/nowhere", "/calculators", "/calculators/", "/calculators/a/b", "/calculators/%E0%A4%A"]) {
      expect(screenAt(path)).toEqual({ name: "home" });
    }
  });
});

function Probe() {
  const { screen, open, goBack } = useNavigation();
  const sheet = useSheet("detail");
  const id = screen.name === "calculator" ? screen.id : undefined;
  return (
    <>
      <ScreenHeader key={id} title={id} back={id === undefined ? undefined : "Home"} />
      <p>{sheet.isOpen ? "sheet open" : "sheet closed"}</p>
      <button
        onClick={() => {
          open({ name: "calculator", id: "abv" });
        }}
      >
        open
      </button>
      <button onClick={sheet.open}>open sheet</button>
      <button onClick={sheet.close}>close sheet</button>
      <button onClick={goBack}>back</button>
    </>
  );
}

function renderProbe() {
  render(
    <StrictMode>
      <NavigationProvider>
        <Probe />
      </NavigationProvider>
    </StrictMode>,
  );
}

const click = (name: string) => fireEvent.click(page.getByRole("button", { name }));
const heading = (name: string) => page.getByRole("heading", { name });

describe("NavigationProvider", () => {
  it("opens a screen, names the window after it, and focuses its heading", () => {
    renderProbe();
    expect(document.title).toBe("BrewTheory");
    expect(heading("BrewTheory")).not.toHaveFocus();

    click("open");
    expect(heading("abv")).toHaveFocus();
    expect(document.title).toBe("abv · BrewTheory");
    expect(window.location.pathname).toBe("/calculators/abv");
  });

  it("adds one entry for two quick clicks", async () => {
    renderProbe();
    const before = window.history.length;
    click("open");
    click("open");
    expect(window.history.length).toBe(before + 1);

    click("back");
    await waitFor(() => {
      expect(heading("BrewTheory")).toHaveFocus();
    });
  });

  it("goes back once for two quick clicks", async () => {
    renderProbe();
    click("open");
    click("open sheet");
    expect(page.getByText("sheet open")).toBeInTheDocument();
    const back = vi.spyOn(window.history, "back");
    click("close sheet");
    click("close sheet");
    expect(back).toHaveBeenCalledOnce();
    await waitFor(() => {
      expect(page.getByText("sheet closed")).toBeInTheDocument();
    });
    // It is closed, so asking again must not leave the screen.
    click("close sheet");
    expect(back).toHaveBeenCalledOnce();
    expect(heading("abv")).toBeInTheDocument();
  });

  it("goes home when there is nothing to go back to", () => {
    window.history.replaceState(null, "", "/calculators/abv");
    renderProbe();
    const before = window.history.length;
    act(() => {
      click("back");
    });
    expect(heading("BrewTheory")).toBeInTheDocument();
    expect(window.location.pathname).toBe("/");
    expect(window.history.length).toBe(before);
  });
});
