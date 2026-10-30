export const GENERAL_TABS = ["appearance", "language", "behavior", "updates"] as const;
export const TOOL_TABS = ["steamcmd", "textures", "editor"] as const;
export const GAME_TABS = ["paths", "game", "sorting"] as const;

export type AppTab = (typeof GENERAL_TABS)[number] | (typeof TOOL_TABS)[number];
export type GameTab = (typeof GAME_TABS)[number];

/** What the settings dialog shows: an app-wide page, or a page of one instance's settings. */
export type SettingsPage =
  { kind: "app"; tab: AppTab } | { kind: "game"; key: string; tab: GameTab };
