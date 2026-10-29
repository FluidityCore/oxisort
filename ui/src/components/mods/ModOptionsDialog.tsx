import { useTranslation } from "react-i18next";

import { ConfirmModsDialog } from "@/components/mods/ConfirmModsDialog";
import type { useModOptions } from "@/hooks/useModOptions";
import type { ModsById } from "@/lib/types";

type ModOptionsDialogProps = {
  options: ReturnType<typeof useModOptions>;
  mods: ModsById;
};

/** Asks before doing the delete or convert option of `options` to its mods. */
export function ModOptionsDialog({ options, mods }: ModOptionsDialogProps) {
  const { t } = useTranslation();
  const { option } = options;
  return (
    <ConfirmModsDialog
      action={options}
      mods={mods}
      title={(count) => (option ? t(`mods.options.${option}.title`, { count }) : "")}
      description={option ? t(`mods.options.${option}.description`) : ""}
      confirmLabel={option ? t(`mods.options.${option}.confirm`) : ""}
      listTestId="mod-option-list"
    />
  );
}
