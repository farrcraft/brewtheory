import type { Calculator } from "../../commands";
import { ScreenHeader } from "../../navigation";

/** A calculator's screen. PLAN-0004/T10 adds its fields and results. */
export function CalculatorScreen({ calculator }: { calculator: Calculator }) {
  return (
    <>
      <ScreenHeader title={calculator.name} back="Home" />
      <p>{calculator.description}</p>
    </>
  );
}
