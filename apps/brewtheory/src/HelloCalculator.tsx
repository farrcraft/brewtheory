import { useRef, useState, type SyntheticEvent } from "react";
import { useCommands, type CommandResult, type ConvertedQuantity } from "./commands";

type ConversionState = { status: "idle" } | { status: "busy" } | CommandResult<ConvertedQuantity>;

/**
 * PLAN-0002's throwaway spike screen: one SG field and a convert action. It shows the core's display string and
 * the warning and error codes as they are; SPEC-0002's calculator shell replaces it. It converts nothing itself.
 */
export function HelloCalculator() {
  const commands = useCommands();
  const [sg, setSg] = useState("");
  const [state, setState] = useState<ConversionState>({ status: "idle" });
  // Only the latest request may set the result, however the answers arrive.
  const latest = useRef(0);

  async function convert(event: SyntheticEvent<HTMLFormElement>) {
    event.preventDefault();
    const request = ++latest.current;
    setState({ status: "busy" });
    const result = await commands.units.convertQuantity({ value: Number(sg), unit: "sg" }, "gravity", "plato");
    if (request === latest.current) setState(result);
  }

  return (
    <section aria-labelledby="hello-calculator">
      <h2 id="hello-calculator">Gravity to °Plato</h2>
      <form onSubmit={(event) => void convert(event)}>
        <label>
          Gravity (SG){" "}
          <input
            type="number"
            step="any"
            inputMode="decimal"
            value={sg}
            onChange={(event) => {
              setSg(event.target.value);
            }}
          />
        </label>{" "}
        <button type="submit" disabled={sg.trim() === "" || state.status === "busy"}>
          Convert
        </button>
      </form>
      {state.status === "ok" && (
        <dl aria-label="Result">
          <dt>°Plato</dt>
          <dd>{state.data.display}</dd>
          <dt>Model</dt>
          <dd>{state.data.model ?? "none"}</dd>
          {state.data.warnings.length > 0 && <dt>Warnings</dt>}
          {state.data.warnings.map((warning) => (
            <dd key={warning.code}>{warning.code}</dd>
          ))}
        </dl>
      )}
      {state.status === "error" && <p role="alert">{state.error.code}</p>}
    </section>
  );
}
