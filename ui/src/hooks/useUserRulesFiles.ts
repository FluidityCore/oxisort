import { t } from "i18next";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";

/** Exports and imports the user's rules, comments and ignored issues as a JSON file. */
export function useUserRulesFiles(gameId: string, onImported: () => Promise<void>) {
  const exportRules = async () => {
    const result = await commands.exportUserRules(gameId);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    if (result.data) toast.success(t("rules.files.exported", { path: result.data }));
  };

  const importRules = async () => {
    const result = await commands.importUserRules(gameId);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    if (!result.data) return;
    await onImported();
    toast.success(
      t("rules.files.imported", { rules: result.data.rules, ignored: result.data.ignored }),
    );
  };

  return { exportRules, importRules };
}
