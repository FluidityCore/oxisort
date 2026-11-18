import { t } from "i18next";

const RESET_IDS = [
  "mod-settings",
  "game-settings",
  "bannerlord-game-options",
  "bannerlord-module-settings",
] as const;
type ResetId = (typeof RESET_IDS)[number];

function isResetId(id: string): id is ResetId {
  return RESET_IDS.some((known) => known === id);
}

/** What the dialogs say about a group of config files, in the interface's language. */
export type ResetTexts = { label: string; description: string; button: string; confirm: string };

/** The words for the reset group `id`; a group the UI doesn't know is named by its id. */
export function resetTexts(id: string): ResetTexts {
  if (!isResetId(id)) return { label: id, description: "", button: id, confirm: id };
  return {
    label: t(`troubleshooting.resets.${id}.label`),
    description: t(`troubleshooting.resets.${id}.description`),
    button: t(`troubleshooting.resets.${id}.button`),
    confirm: t(`troubleshooting.resets.${id}.confirm`),
  };
}
