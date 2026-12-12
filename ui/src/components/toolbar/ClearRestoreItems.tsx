import { useState } from "react";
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
import { Checkbox } from "@/components/ui/checkbox";
import { MenubarItem } from "@/components/ui/menubar";
import { isExpansion, isOfficial } from "@/lib/modActions";
import type { Mod } from "@/lib/types";

export type ClearRestoreProps = {
  /** Whether the active list differs from the last one loaded or saved. */
  canRestore: boolean;
  onClear: (removeExpansions: boolean) => void;
  onRestore: () => void;
};

export type Asking = "clear" | "restore" | null;

type ItemsProps = { disabled: boolean; canRestore: boolean; onAsk: (asking: Asking) => void };

/** The menu items that empty the active list or bring it back. */
export function ClearRestoreItems({ disabled, canRestore, onAsk }: ItemsProps) {
  const { t } = useTranslation();
  return (
    <>
      <MenubarItem disabled={disabled} onSelect={() => onAsk("clear")}>
        {t("toolbar.clear.menu")}
      </MenubarItem>
      <MenubarItem disabled={disabled || !canRestore} onSelect={() => onAsk("restore")}>
        {t("toolbar.restore.menu")}
      </MenubarItem>
    </>
  );
}

type DialogsProps = Omit<ClearRestoreProps, "canRestore"> & {
  asking: Asking;
  /** Installed mods: what a cleared list keeps depends on the official ones among them. */
  mods: Mod[];
  onClose: () => void;
};

/** The confirmations. They live outside the menu, which unmounts when it closes. */
export function ClearRestoreDialogs(props: DialogsProps) {
  const { asking, mods, onClose, onClear, onRestore } = props;
  return (
    <>
      <ClearDialog
        open={asking === "clear"}
        keepsOfficial={mods.some(isOfficial)}
        hasExpansions={mods.some(isExpansion)}
        onClose={onClose}
        onConfirm={onClear}
      />
      <RestoreDialog open={asking === "restore"} onClose={onClose} onConfirm={onRestore} />
    </>
  );
}

type ClearDialogProps = {
  open: boolean;
  /** Some installed mod is official content, which the cleared list keeps. */
  keepsOfficial: boolean;
  /** Some of it is an expansion, which the user may remove too. */
  hasExpansions: boolean;
  onClose: () => void;
  onConfirm: (removeExpansions: boolean) => void;
};

function ClearDialog({ open, keepsOfficial, hasExpansions, onClose, onConfirm }: ClearDialogProps) {
  const { t } = useTranslation();
  const [removeExpansions, setRemoveExpansions] = useState(false);
  return (
    <AlertDialog
      open={open}
      onOpenChange={(next) => {
        if (!next) onClose();
        setRemoveExpansions(false);
      }}
    >
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{t("toolbar.clear.title")}</AlertDialogTitle>
          <AlertDialogDescription>
            {t(keepsOfficial ? "toolbar.clear.description" : "toolbar.clear.descriptionAll")}
          </AlertDialogDescription>
        </AlertDialogHeader>
        {hasExpansions && (
          <label className="flex items-center gap-2 text-sm">
            <Checkbox
              checked={removeExpansions}
              onCheckedChange={(next) => setRemoveExpansions(next === true)}
            />
            {t("toolbar.clear.expansions")}
          </label>
        )}
        <AlertDialogFooter>
          <AlertDialogCancel>{t("common.cancel")}</AlertDialogCancel>
          <AlertDialogAction variant="destructive" onClick={() => onConfirm(removeExpansions)}>
            {t("toolbar.clear.confirm")}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}

type RestoreDialogProps = { open: boolean; onClose: () => void; onConfirm: () => void };

function RestoreDialog({ open, onClose, onConfirm }: RestoreDialogProps) {
  const { t } = useTranslation();
  return (
    <AlertDialog open={open} onOpenChange={(next) => !next && onClose()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{t("toolbar.restore.title")}</AlertDialogTitle>
          <AlertDialogDescription>{t("toolbar.restore.description")}</AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>{t("common.cancel")}</AlertDialogCancel>
          <AlertDialogAction variant="destructive" onClick={onConfirm}>
            {t("toolbar.restore.confirm")}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
