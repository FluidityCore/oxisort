/** The main views of an open instance, one tab each. */
export type MainView = "mods" | "log" | "files" | "workshop" | "patches";

export type EscapeAction = "ignore" | "clear-field" | "return-to-mods";

/** Chooses how Escape leaves a secondary view without interrupting overlays or text editing. */
export function logEscapeAction(
  overlayIsOpen: boolean,
  textFieldHasContent: boolean,
): EscapeAction {
  if (overlayIsOpen) return "ignore";
  return textFieldHasContent ? "clear-field" : "return-to-mods";
}
