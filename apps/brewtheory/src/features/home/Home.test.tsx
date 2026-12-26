import { render, screen, within } from "@testing-library/react";
import { expect, it } from "vitest";
import { Home } from ".";
import { NavigationProvider } from "../../navigation";

it("lists every calculator under its group, in the given order (SPEC-0002 AC-1)", () => {
  // The core decides the order. Its only calculators so far are in one group, so these are made up.
  const names = ["Unit conversion", "Gravity & ABV", "Carbonation", "Yeast"];
  const groups = names.map((name) => ({
    name,
    calculators: ["first", "second"].map((nth) => ({
      id: `${name} ${nth}`,
      name: `${name} ${nth}`,
      description: `What ${name} ${nth} is for`,
      inputs: [],
      outputs: [],
    })),
  }));
  render(
    <NavigationProvider>
      <Home groups={groups} version="1.2.3" />
    </NavigationProvider>,
  );

  expect(screen.getAllByRole("heading", { level: 2 }).map((heading) => heading.textContent)).toEqual(names);
  const lists = screen.getAllByRole("list");
  expect(lists).toHaveLength(4);
  lists.forEach((list, index) => {
    const rows = within(list).getAllByRole("button");
    expect(rows).toHaveLength(2);
    expect(rows[0]).toHaveAccessibleName(`${names[index] ?? ""} first`);
    expect(rows[1]).toHaveAccessibleDescription(`What ${names[index] ?? ""} second is for`);
  });
  expect(screen.getByText("Version 1.2.3")).toBeInTheDocument();
});
