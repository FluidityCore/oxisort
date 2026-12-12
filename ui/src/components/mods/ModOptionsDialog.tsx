import { useTranslation } from "react-i18next";

import { ConfirmModsDialog } from "@/components/mods/ConfirmModsDialog";
import { useWorkshopSiblings } from "@/components/mods/WorkshopSiblings";
import type { useModOptions } from "@/hooks/useModOptions";
import { descriptionKey, type ModOption } from "@/lib/modOptions";
import type { ModsById } from "@/lib/types";

/** The options after which Steam removes the mods' whole Workshop items. */
const LEAVE_THE_WORKSHOP: readonly ModOption[] = ["deleteAndUnsubscribe", "toLocal"];

type ModOptionsDialogProps = {
  options: ReturnType<typeof useModOptions>;
  mods: ModsById;
  /** Ids of the active list, to mark the other mods that leave with an item. */
  active: readonly string[];
  /** Whether the game's textures can be optimized, so clearing a mod out keeps its `.dds` ones. */
  textures: boolean;
};

/**
 * Asks before doing the delete or convert option of `options` to its mods. When it unsubscribes
 * from items that hold other mods, it names them too and waits until the user accepts it.
 */
export function ModOptionsDialog({ options, mods, active, textures }: ModOptionsDialogProps) {
  const { t } = useTranslation();
  const { option } = options;
  const leaves = option !== null && LEAVE_THE_WORKSHOP.includes(option);
  const { action, canConfirm, notice } = useWorkshopSiblings(options, mods, active, leaves);
  return (
    <ConfirmModsDialog
      action={action}
      mods={mods}
      title={(count) => (option ? t(`mods.options.${option}.title`, { count }) : "")}
      description={option ? t(descriptionKey(option, textures)) : ""}
      confirmLabel={option ? t(`mods.options.${option}.confirm`) : ""}
      listTestId="mod-option-list"
      canConfirm={canConfirm}
    >
      {notice}
    </ConfirmModsDialog>
  );
}
