export type ShortcutId = "open" | "append" | "export" | "save" | "settings" | "search" | "log";

type Shortcut = { key: string; shift?: boolean; alt?: boolean; label: string };

/** The global shortcuts; every one needs Ctrl (or Cmd). `label` is what the UI shows. */
export const SHORTCUTS: Record<ShortcutId, Shortcut> = {
  open: { key: "o", label: "Ctrl+O" },
  append: { key: "o", alt: true, label: "Ctrl+Alt+O" },
  export: { key: "s", shift: true, label: "Ctrl+Shift+S" },
  save: { key: "s", label: "Ctrl+S" },
  settings: { key: ",", label: "Ctrl+," },
  search: { key: "f", label: "Ctrl+F" },
  log: { key: "l", label: "Ctrl+L" },
};

/** The key pressed; with Alt held (AltGr on some layouts) it comes from the physical key. */
function keyOf(event: KeyboardEvent): string {
  if (event.altKey && event.code.startsWith("Key")) return event.code.slice(3).toLowerCase();
  return event.key.toLowerCase();
}

export function matchShortcut(event: KeyboardEvent): ShortcutId | null {
  if (!(event.ctrlKey || event.metaKey)) return null;
  const key = keyOf(event);
  for (const [id, shortcut] of Object.entries(SHORTCUTS) as [ShortcutId, Shortcut][]) {
    const same = shortcut.key === key;
    if (same && event.shiftKey === !!shortcut.shift && event.altKey === !!shortcut.alt) return id;
  }
  return null;
}

/** The shortcut for `aria-keyshortcuts`, e.g. `Control+Alt+O`. */
export function ariaShortcut(id: ShortcutId): string {
  return SHORTCUTS[id].label.replace("Ctrl", "Control");
}
