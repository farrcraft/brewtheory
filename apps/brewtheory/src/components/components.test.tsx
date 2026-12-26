import { fireEvent, render, screen, within } from "@testing-library/react";
import { useState } from "react";
import { describe, expect, it, vi } from "vitest";
import { Button, IconButton, CloseIcon, Message, NumberField, RadioRows, UnitButton } from ".";
import type { ErrorDto } from "../commands";

function renderField(props: Partial<Parameters<typeof NumberField>[0]> = {}) {
  const onChange = vi.fn();
  render(<NumberField label="Gravity" text="" onChange={onChange} unit="SG" allowsNegative={false} {...props} />);
  return { field: screen.getByRole("textbox", { name: "Gravity" }), onChange };
}

describe("NumberField", () => {
  it("asks for a decimal keyboard, or for one with a minus sign (SPEC-0002 AC-26)", () => {
    const { field } = renderField();
    expect(field).toHaveAttribute("type", "text");
    expect(field).toHaveAttribute("inputmode", "decimal");
  });

  it("asks for a keyboard with a minus sign where negatives are allowed (SPEC-0002 AC-26)", () => {
    // iOS's decimal keyboard has none.
    expect(renderField({ allowsNegative: true }).field).toHaveAttribute("inputmode", "text");
  });

  it("passes on the raw text, whatever it is", () => {
    const { field, onChange } = renderField();
    fireEvent.change(field, { target: { value: "1.0.5 x" } });
    expect(onChange).toHaveBeenCalledExactlyOnceWith("1.0.5 x");
  });

  it("is described by its help and its unit", () => {
    const { field } = renderField({ help: "Read it at 20 °C." });
    expect(field).toHaveAccessibleDescription("SG Read it at 20 °C.");
    expect(field).toHaveAttribute("aria-invalid", "false");
    expect(screen.queryByRole("button")).not.toBeInTheDocument();
  });

  it("offers the unit switch only when there is one", () => {
    const onUnitClick = vi.fn();
    renderField({ onUnitClick });
    fireEvent.click(screen.getByRole("button", { name: "SG, unit of Gravity" }));
    expect(onUnitClick).toHaveBeenCalledOnce();
  });

  const showsError = (error: ErrorDto, text: string) => {
    const { field } = renderField({ text: "x", onUnitClick: vi.fn(), error });
    expect(field).toHaveAttribute("aria-invalid", "true");
    expect(field).toHaveAccessibleDescription(new RegExp(text));
    expect(screen.getByText(text)).toBeVisible();
  };

  it("names the field when the text isn't a number (SPEC-0001 AC-14)", () => {
    showsError({ code: "units.not_a_number", params: {} }, "Enter a number for Gravity");
  });

  it("states the limit in the field's unit (SPEC-0001 AC-15, SPEC-0002 AC-15)", () => {
    showsError(
      { code: "units.out_of_range", params: { max_display: "1.200 SG" } },
      "Gravity must be at most 1.200 SG.",
    );
  });

  it("shows the generic text for an unknown code (SPEC-0002 AC-14)", () => {
    showsError({ code: "future.code", params: {} }, "This value can't be used");
  });
});

describe("Message", () => {
  it("tells a warning from an error by its icon's name, not only by color", () => {
    render(
      <>
        <Message kind="warning">Untested</Message>
        <Message kind="error">Rejected</Message>
      </>,
    );
    expect(screen.getAllByRole("img").map((icon) => icon.getAttribute("aria-label"))).toEqual(["Warning", "Error"]);
  });
});

describe("RadioRows", () => {
  it("is a named group with one choice", () => {
    function Units() {
      const [unit, setUnit] = useState("sg");
      const options = [
        { id: "sg", label: "SG" },
        { id: "plato", label: "°P" },
      ];
      return <RadioRows legend="Unit" options={options} value={unit} onChange={setUnit} />;
    }
    render(<Units />);
    const group = within(screen.getByRole("group", { name: "Unit" }));
    expect(group.getByRole("radio", { name: "SG" })).toBeChecked();
    fireEvent.click(group.getByText("°P"));
    expect(group.getByRole("radio", { name: "°P" })).toBeChecked();
    expect(group.getByRole("radio", { name: "SG" })).not.toBeChecked();
  });
});

describe("buttons", () => {
  it("have a name and take focus when pressed, so a sheet can return it", () => {
    const onClick = vi.fn();
    render(
      <>
        <Button onClick={onClick}>Clear</Button>
        <IconButton label="Close" icon={<CloseIcon />} onClick={onClick} />
        <UnitButton unit="°P" of="Gravity" onClick={onClick} />
      </>,
    );
    for (const name of ["Clear", "Close", "°P, unit of Gravity"]) {
      const button = screen.getByRole("button", { name });
      fireEvent.click(button);
      expect(button).toHaveFocus();
    }
    expect(onClick).toHaveBeenCalledTimes(3);
  });
});
