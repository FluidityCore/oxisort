import { useTranslation } from "react-i18next";

import { ConfirmModsDialog } from "@/components/mods/ConfirmModsDialog";
import type { ToddsRun } from "@/hooks/useToddsRun";
import type { ModsById } from "@/lib/types";

/** Asks before deleting the optimized textures of the mods in `run.cleaning.pending`. */
export function CleanTexturesDialog({ run, mods }: { run: ToddsRun; mods: ModsById }) {
  const { t } = useTranslation();
  return (
    <ConfirmModsDialog
      action={run.cleaning}
      mods={mods}
      title={(count) => t("textures.clean.title", { count })}
      description={t("textures.clean.description")}
      confirmLabel={t("textures.clean.confirm")}
      listTestId="clean-textures-list"
    />
  );
}
