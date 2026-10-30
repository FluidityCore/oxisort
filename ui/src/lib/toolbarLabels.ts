import { t } from "i18next";

import type { ToolbarLabels } from "@/bindings";

/**
 * The words on the Workshop browser's toolbar, in the interface's language.
 * Counts are left as `{count}` for the toolbar to fill in.
 */
export function toolbarLabels(): ToolbarLabels {
  return {
    back: t("workshop.browser.back"),
    address: t("workshop.browser.address"),
    installed: t("workshop.browser.installed"),
    added: t("workshop.browser.added"),
    add_to_list: t("workshop.browser.addToList"),
    add_all: t("workshop.browser.addAll"),
    add_missing: t("workshop.browser.addMissing"),
    subscribe: t("workshop.browser.subscribe"),
    list: t("workshop.browser.list"),
  };
}
