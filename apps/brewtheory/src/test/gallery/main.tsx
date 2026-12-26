import { StrictMode, useState } from "react";
import { createRoot } from "react-dom/client";
import { BackIcon, Button, IconButton, Message, NumberField, RadioRows, Sheet } from "../../components";
import { NavigationProvider, useSheet } from "../../navigation";
import "../../styles/tokens.css";
import "../../styles/fonts.css";
import "../../styles/base.css";

const UNITS = [
  { id: "sg", label: "SG" },
  { id: "plato", label: "°P" },
  { id: "brix", label: "°Bx" },
];

/** How long the slow sheet's parent takes to close it. Going back in history isn't instant either. */
const SLOW_CLOSE_MS = 300;

/** The shared components on one page, for e2e/components.spec.ts. The app's build doesn't contain it. */
function Gallery() {
  const [text, setText] = useState("1.050");
  const [unit, setUnit] = useState("sg");
  const [slowOpen, setSlowOpen] = useState(false);
  const unitSheet = useSheet("unit");
  const close = () => {
    setSlowOpen(false);
  };

  return (
    <main style={{ display: "grid", gap: "var(--space-6)", padding: "var(--space-4)" }}>
      <h1>Component gallery</h1>
      <div style={{ display: "flex", flexWrap: "wrap", gap: "var(--space-2)" }}>
        <IconButton label="Back" icon={<BackIcon />} onClick={close} />
        <Button variant="primary" onClick={close}>
          Primary
        </Button>
        <Button
          onClick={() => {
            setSlowOpen(true);
          }}
        >
          Open slow sheet
        </Button>
      </div>
      <NumberField
        label="Gravity"
        help="Read it at 20 °C."
        text={text}
        onChange={setText}
        unit={UNITS.find(({ id }) => id === unit)?.label ?? ""}
        onUnitClick={unitSheet.open}
        allowsNegative={false}
      />
      <NumberField
        label="Temperature"
        text="-300"
        onChange={setText}
        unit="°C"
        allowsNegative
        error={{ code: "units.out_of_range", params: { min_display: "-273.1 °C" } }}
      />
      <Message kind="warning">Gravity is outside 1.000 to 1.129 SG, the range this model was tested on.</Message>
      <Sheet open={unitSheet.isOpen} onClose={unitSheet.close} title="Unit of Gravity">
        <RadioRows legend="Show it in" options={UNITS} value={unit} onChange={setUnit} />
      </Sheet>
      <Sheet
        open={slowOpen}
        onClose={() => {
          setTimeout(close, SLOW_CLOSE_MS);
        }}
        title="Slow sheet"
      >
        {Array.from({ length: 40 }, (_, line) => (
          <p key={line}>Line {line + 1}</p>
        ))}
      </Sheet>
    </main>
  );
}

const root = document.getElementById("root");
if (root === null) throw new Error("index.html has no #root element");
createRoot(root).render(
  <StrictMode>
    <NavigationProvider>
      <Gallery />
    </NavigationProvider>
  </StrictMode>,
);
