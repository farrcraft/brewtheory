import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { CommandsProvider, selectCommandClient } from "./commands";
import "./styles/tokens.css";
import "./styles/fonts.css";
import "./styles/base.css";
import "./styles/outdated.css";

const root = document.getElementById("root");
if (root === null) {
  throw new Error("index.html has no #root element");
}

createRoot(root).render(
  <StrictMode>
    <CommandsProvider client={selectCommandClient()}>
      <App />
    </CommandsProvider>
  </StrictMode>,
);
