import { useMemo, useState, type ReactNode } from "react";
import { useTranslation } from "react-i18next";

import type { PendingModAction } from "@/components/mods/ConfirmModsDialog";
import { Badge } from "@/components/ui/badge";
import { Checkbox } from "@/components/ui/checkbox";
import { workshopSiblings } from "@/lib/modOptions";
import type { Mod, ModsById } from "@/lib/types";

/**
 * For an action that unsubscribes from the Workshop items of `action.pending`: the action to
 * confirm, whether it can be, and the block naming the other mods that leave with the items,
 * which the user has to accept. With `applies` false nothing else leaves.
 */
export function useWorkshopSiblings(
  action: PendingModAction,
  mods: ModsById,
  active: readonly string[],
  applies = true,
): { action: PendingModAction; canConfirm: boolean; notice: ReactNode } {
  const [accepted, setAccepted] = useState(false);
  const { pending } = action;
  const siblings = useMemo(
    () => (applies ? workshopSiblings(pending, mods) : []),
    [applies, pending, mods],
  );
  return {
    action: unaccepting(action, () => setAccepted(false)),
    canConfirm: siblings.length === 0 || accepted,
    notice: siblings.length > 0 && (
      <SiblingMods siblings={siblings} active={active} accepted={accepted} onAccept={setAccepted} />
    ),
  };
}

/** `action`, calling `unaccept` when it is confirmed or cancelled so the next dialog asks again. */
function unaccepting(action: PendingModAction, unaccept: () => void): PendingModAction {
  return {
    pending: action.pending,
    confirm: () => {
      unaccept();
      return action.confirm();
    },
    cancel: () => {
      unaccept();
      action.cancel();
    },
  };
}

type SiblingModsProps = {
  siblings: Mod[];
  active: readonly string[];
  accepted: boolean;
  onAccept: (accepted: boolean) => void;
};

/** The other mods that leave with the items, the active ones marked, and the box accepting it. */
function SiblingMods({ siblings, active, accepted, onAccept }: SiblingModsProps) {
  const { t } = useTranslation();
  const count = siblings.length;
  return (
    <div className="flex flex-col gap-2 text-sm">
      <p className="text-muted-foreground">{t("mods.unsubscribeDialog.siblings", { count })}</p>
      <ul className="max-h-48 overflow-y-auto" data-testid="unsubscribe-siblings">
        {siblings.map((mod) => (
          <li key={mod.id.id} className="flex items-center gap-2" data-mod-id={mod.id.id}>
            <span className="truncate">{mod.name}</span>
            {active.includes(mod.id.id) && (
              <Badge variant="secondary">{t("mods.unsubscribeDialog.inActiveList")}</Badge>
            )}
          </li>
        ))}
      </ul>
      <label className="flex items-center gap-2">
        <Checkbox checked={accepted} onCheckedChange={(next) => onAccept(next === true)} />
        {t("mods.unsubscribeDialog.acceptSiblings", { count })}
      </label>
    </div>
  );
}
