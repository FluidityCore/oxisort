import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";

import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { modsOf } from "@/lib/modActions";
import type { ModsById } from "@/lib/types";

/** A destructive action waiting for the user to confirm it on `pending` mods. */
export type PendingModAction = {
  pending: string[];
  confirm: () => Promise<void>;
  cancel: () => void;
};

type ConfirmModsDialogProps = {
  action: PendingModAction;
  mods: ModsById;
  /** Title for that many mods. */
  title: (count: number) => string;
  description: string;
  confirmLabel: string;
  listTestId: string;
  /** What else the action does, shown below the list. */
  children?: ReactNode;
  /** Whether the user may confirm yet; true unless given. */
  canConfirm?: boolean;
};

/** Lists the mods of `action.pending` and asks before acting on them. */
export function ConfirmModsDialog({
  action,
  mods,
  children,
  canConfirm = true,
  ...text
}: ConfirmModsDialogProps) {
  const { t } = useTranslation();
  const listed = modsOf(action.pending, mods);
  return (
    <AlertDialog open={listed.length > 0} onOpenChange={(open) => !open && action.cancel()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{text.title(listed.length)}</AlertDialogTitle>
          <AlertDialogDescription>{text.description}</AlertDialogDescription>
        </AlertDialogHeader>
        <ul className="max-h-48 overflow-y-auto text-sm" data-testid={text.listTestId}>
          {listed.map((mod) => (
            <li key={mod.id.id} className="truncate">
              {mod.name}
            </li>
          ))}
        </ul>
        {children}
        <AlertDialogFooter>
          <AlertDialogCancel>{t("common.cancel")}</AlertDialogCancel>
          <AlertDialogAction
            variant="destructive"
            disabled={!canConfirm}
            onClick={() => void action.confirm()}
          >
            {text.confirmLabel}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
