import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";

import { ConfirmModsDialog, type PendingModAction } from "@/components/mods/ConfirmModsDialog";
import { Badge } from "@/components/ui/badge";
import { Checkbox } from "@/components/ui/checkbox";
import { workshopSiblings } from "@/lib/modOptions";
import type { Mod, ModsById } from "@/lib/types";

type UnsubscribeModsDialogProps = {
  unsubscription: PendingModAction;
  mods: ModsById;
  /** Ids of the active list, to mark the other mods that leave with an item. */
  active: readonly string[];
};

/**
 * Asks before unsubscribing from the Workshop mods of `unsubscription.pending`. When their
 * items hold other mods, it names them too and waits until the user accepts that they leave.
 */
export function UnsubscribeModsDialog({
  unsubscription,
  mods,
  active,
}: UnsubscribeModsDialogProps) {
  const { t } = useTranslation();
  const [accepted, setAccepted] = useState(false);
  const { pending } = unsubscription;
  const siblings = useMemo(() => workshopSiblings(pending, mods), [pending, mods]);
  return (
    <ConfirmModsDialog
      action={unaccepting(unsubscription, () => setAccepted(false))}
      mods={mods}
      title={(count) => t("mods.unsubscribeDialog.title", { count })}
      description={t("mods.unsubscribeDialog.description")}
      confirmLabel={t("mods.unsubscribeDialog.confirm")}
      listTestId="unsubscribe-list"
      canConfirm={siblings.length === 0 || accepted}
    >
      {siblings.length > 0 && (
        <SiblingMods
          siblings={siblings}
          active={active}
          accepted={accepted}
          onAccept={setAccepted}
        />
      )}
    </ConfirmModsDialog>
  );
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
