import { t } from "i18next";

import type { FolderId } from "@/bindings";
import { sourceLabel } from "@/lib/sourceLabel";

/** The name of a folder the Folders menu opens, in the interface's language. */
export function folderLabel(id: FolderId): string {
  switch (id.kind) {
    case "Game":
      return t("toolbar.folders.game");
    case "Config":
      return t("toolbar.folders.config");
    case "Logs":
      return t("toolbar.folders.logs");
    case "AppLogs":
      return t("toolbar.folders.appLogs");
    case "ModRoot":
      return t("toolbar.folders.modRoot", { source: sourceLabel(id.label) });
    case "App":
      return t("toolbar.folders.app");
  }
}
