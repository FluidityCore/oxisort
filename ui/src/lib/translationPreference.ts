const STORAGE_KEY = "oxisort.translationStatus";

/** Whether this viewer turned the translation status on last time; off if unknown or unreadable. */
export function loadTranslationStatus(): boolean {
  try {
    return localStorage.getItem(STORAGE_KEY) === "true";
  } catch {
    return false;
  }
}

export function saveTranslationStatus(on: boolean): void {
  try {
    localStorage.setItem(STORAGE_KEY, String(on));
  } catch {
    // Storage can be blocked; the choice then lasts until the app closes.
  }
}
