import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { commands } from "./bindings";
import { initI18n } from "./i18n";
import "./index.css";

const root = document.getElementById("root");
if (!root) {
  throw new Error("Root element #root not found");
}

// The saved language is applied before the first render, so no screen flashes in the wrong one.
void commands
  .getAppSettings()
  .then((settings) => settings.language)
  .catch(() => null)
  .then(initI18n)
  .then(() => {
    createRoot(root).render(
      <StrictMode>
        <App />
      </StrictMode>,
    );
  });
