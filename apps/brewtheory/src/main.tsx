import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { CommandsProvider, selectCommandClient } from "./commands";
import { followDisplay } from "./display";
import "./styles/tokens.css";
import "./styles/fonts.css";
import "./styles/base.css";
import "./styles/outdated.css";

const root = document.getElementById("root");
if (root === null) {
  throw new Error("index.html has no #root element");
}

followDisplay();
// The body scrolls instead of the page (base.css), and without focus it wouldn't scroll with the keyboard.
document.body.focus();
const reactRoot = createRoot(root);

// Not a top-level await: the mock's chunk may import from this one, and would then wait for it forever.
void selectCommandClient().then((client) => {
  reactRoot.render(
    <StrictMode>
      <CommandsProvider client={client}>
        <App />
      </CommandsProvider>
    </StrictMode>,
  );
});
