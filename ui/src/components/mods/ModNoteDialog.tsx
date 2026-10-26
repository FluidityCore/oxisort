import { useTranslation } from "react-i18next";

import { ModNoteEditor } from "@/components/mods/ModNoteEditor";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import type { Mod, ModNote } from "@/lib/types";

type ModNoteDialogProps = {
  /** The mod being edited; the dialog is open while there is one. */
  mod: Mod | null;
  note: ModNote | undefined;
  onChange: (id: string, note: ModNote) => void;
  onClose: () => void;
};

/** The notes editor of a mod, opened from its context menu. */
export function ModNoteDialog({ mod, note, onChange, onClose }: ModNoteDialogProps) {
  const { t } = useTranslation();
  return (
    <Dialog open={mod !== null} onOpenChange={(open) => !open && onClose()}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{t("mods.notes.title")}</DialogTitle>
          <DialogDescription>{mod?.name}</DialogDescription>
        </DialogHeader>
        {mod && <ModNoteEditor note={note} onChange={(next) => onChange(mod.id.id, next)} />}
      </DialogContent>
    </Dialog>
  );
}
