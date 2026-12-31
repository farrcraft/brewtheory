import { fireEvent, screen, waitFor, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { extract, field, openCalculator, temperature, type } from "./testing";

const press = (name: string) => {
  fireEvent.click(screen.getByRole("button", { name }));
};
const sheet = () => within(screen.getByRole("dialog"));

describe("the unit of a field", () => {
  it("switches there and back without changing the quantity (SPEC-0001 AC-23)", async () => {
    await openCalculator("reference_a");
    await type("Gravity", "1.050");
    await waitFor(() => {
      expect(temperature()).toHaveTextContent("158.0 °F");
    });
    press("SG, unit of Gravity");
    fireEvent.click(sheet().getByRole("radio", { name: "°P" }));

    expect(await screen.findByRole("button", { name: "°P, unit of Gravity", hidden: true })).toBeInTheDocument();
    expect(sheet().getByText("12.4 °P")).toBeInTheDocument();
    expect(sheet().getByRole("status")).toHaveTextContent("You chose °P for the current calculation only.");
    expect(document.querySelector('input[value="12.4"]')).toBeInTheDocument();
    expect(temperature()).toHaveTextContent("158.0 °F");
  });

  it("reads a text that isn't valid in the new unit (PLAN-0004, open question 4)", async () => {
    await openCalculator("reference_a");
    await type("Gravity", "12");
    expect(await screen.findByText(/^Gravity must be between/)).toBeInTheDocument();
    press("SG, unit of Gravity");
    fireEvent.click(sheet().getByRole("radio", { name: "°P" }));
    expect(await sheet().findByText("12 °P")).toBeInTheDocument();
    expect(screen.queryByText(/^Gravity must be between/)).not.toBeInTheDocument();
  });

  it("offers every unit, and no default for the one that is preferred already", async () => {
    await openCalculator("reference_a");
    await field("Gravity");
    press("SG, unit of Gravity");
    expect(
      sheet()
        .getAllByRole("radio")
        .map((radio) => radio.closest("label")?.textContent),
    ).toEqual(["SG", "°P", "°Bx"]);
    expect(sheet().getByRole("status")).toHaveTextContent("SG is your unit for gravity.");
    expect(sheet().queryByRole("button", { name: /by default/ })).not.toBeInTheDocument();
  });
});

describe("the unit of a result", () => {
  it("switches, and brings the scale of the new unit (SPEC-0002 AC-37)", async () => {
    await openCalculator("reference_a");
    await type("Gravity", "1.050");
    await waitFor(() => {
      expect(temperature()).toHaveTextContent("158.0 °F");
    });
    press("°F, unit of Test temperature");
    fireEvent.click(sheet().getByRole("radio", { name: "°C" }));
    await waitFor(() => {
      expect(temperature()).toHaveTextContent("70.0 °C");
    });
    const numbers = [...document.querySelectorAll("[data-scale] > :last-child > *")].map((each) => each.textContent);
    expect([numbers[0], numbers.at(-1)]).toEqual(["0", "100"]);
  });

  it("can become the default, which keeps what was typed (SPEC-0001 R-18)", async () => {
    await openCalculator("reference_a");
    await type("Gravity", "1.050");
    await waitFor(() => {
      expect(temperature()).toHaveTextContent("158.0 °F");
    });
    press("°F, unit of Test temperature");
    fireEvent.click(sheet().getByRole("radio", { name: "°C" }));
    fireEvent.click(await sheet().findByRole("button", { name: "Use °C by default" }));
    await waitFor(() => {
      expect(sheet().getByRole("status")).toHaveTextContent("°C is your unit for temperature.");
    });
    expect(sheet().getByRole("status")).toHaveFocus();
    expect(sheet().queryByRole("button", { name: /by default/ })).not.toBeInTheDocument();
    expect(temperature()).toHaveTextContent("70.0 °C");
    expect(document.querySelector('input[value="1.050"]')).toBeInTheDocument();
  });

  it("has no switch if the result has one unit", async () => {
    await openCalculator("reference_a");
    await field("Gravity");
    expect(within(extract()).queryByRole("button", { name: /unit of/ })).not.toBeInTheDocument();
    // A result without a value keeps its switch, because its scale is in that unit.
    expect(within(temperature()).getByRole("button", { name: "°F, unit of Test temperature" })).toBeInTheDocument();
  });
});
