import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { commands } from "./bindings";
import { initI18n } from "./i18n";
import "./index.css";
import { applyAppearance, applyCachedAppearance } from "./lib/appearance";

const root = document.getElementById("root");
if (!root) {
  throw new Error("Root element #root not found");
}

// The last run's look is applied right away and the saved language and look before the first
// render, so no screen flashes in the wrong theme, font or language.
applyCachedAppearance();
void commands
  .getAppSettings()
  .catch(() => null)
  .then((settings) => {
    if (settings) applyAppearance(settings.appearance);
    return initI18n(settings?.language);
  })
  .then(() => {
    createRoot(root).render(
      <StrictMode>
        <App />
      </StrictMode>,
    );
  });
