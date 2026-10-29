import { useState, type FormEvent } from "react";
import { useTranslation } from "react-i18next";

import type { Seed } from "@/bindings";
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
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import type { InstancesApi } from "@/hooks/useInstances";

export type InstanceDialog = "new" | "rename" | "delete" | null;

type InstanceDialogsProps = {
  gameId: string;
  instances: InstancesApi;
  open: InstanceDialog;
  onClose: () => void;
};

/** The dialogs of the instance menu. The name dialogs remount when opened, so their fields start fresh. */
export function InstanceDialogs({ gameId, instances, open, onClose }: InstanceDialogsProps) {
  const { actions, current, error } = instances;
  const name = current?.name ?? "";
  return (
    <>
      <NameDialog
        key={`new-${open === "new"}`}
        kind="new"
        open={open === "new"}
        initial=""
        error={error}
        onClose={onClose}
        onSubmit={(value, start) => actions.create(value, seedFor(start, gameId))}
      />
      <NameDialog
        key={`rename-${open === "rename"}`}
        kind="rename"
        open={open === "rename"}
        initial={name}
        error={error}
        onClose={onClose}
        onSubmit={(value) => actions.rename(value)}
      />
      <DeleteDialog
        open={open === "delete"}
        name={name}
        onClose={onClose}
        onConfirm={actions.remove}
      />
    </>
  );
}

type Start = Seed["kind"];

function seedFor(start: Start, from: string): Seed {
  return start === "Empty" ? { kind: "Empty" } : { kind: start, from };
}

type NameDialogProps = {
  kind: "new" | "rename";
  open: boolean;
  initial: string;
  error: string | null;
  onClose: () => void;
  /** Resolves to whether it worked; the dialog closes only then. */
  onSubmit: (name: string, start: Start) => Promise<boolean>;
};

function NameDialog({ kind, open, initial, error, onClose, onSubmit }: NameDialogProps) {
  const { t } = useTranslation();
  const [name, setName] = useState(initial);
  const [start, setStart] = useState<Start>("Empty");
  const submit = async (event: FormEvent) => {
    event.preventDefault();
    if (await onSubmit(name, start)) onClose();
  };
  return (
    <Dialog open={open} onOpenChange={(next) => !next && onClose()}>
      <DialogContent>
        <form onSubmit={(event) => void submit(event)} className="flex flex-col gap-3">
          <DialogHeader>
            <DialogTitle>{t(`instances.${kind}.title`)}</DialogTitle>
            <DialogDescription>{t(`instances.${kind}.description`)}</DialogDescription>
          </DialogHeader>
          <Input
            autoFocus
            value={name}
            onChange={(e) => setName(e.target.value)}
            aria-label={t("instances.name")}
            aria-invalid={error !== null}
          />
          {kind === "new" && <StartChoice value={start} onChange={setStart} />}
          {error && <p className="text-sm text-destructive">{error}</p>}
          <DialogFooter>
            <Button type="button" variant="outline" onClick={onClose}>
              {t("common.cancel")}
            </Button>
            <Button type="submit">{t(`instances.${kind}.confirm`)}</Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}

const STARTS: Start[] = ["Empty", "Paths", "Clone"];

type StartChoiceProps = { value: Start; onChange: (value: Start) => void };

/** How the new instance starts: empty, with the open instance's folders, or a full copy of it. */
function StartChoice({ value, onChange }: StartChoiceProps) {
  const { t } = useTranslation();
  return (
    <fieldset className="flex flex-col gap-1.5 text-sm">
      <legend className="mb-1 font-medium">{t("instances.start.title")}</legend>
      {STARTS.map((start) => (
        <label key={start} className="flex items-start gap-2">
          <input
            type="radio"
            name="instance-start"
            className="mt-1 accent-primary"
            checked={value === start}
            onChange={() => onChange(start)}
          />
          <span>
            {t(`instances.start.${start}`)}
            <span className="block text-muted-foreground">{t(`instances.start.${start}Help`)}</span>
          </span>
        </label>
      ))}
    </fieldset>
  );
}

type DeleteDialogProps = {
  open: boolean;
  name: string;
  onClose: () => void;
  onConfirm: () => Promise<boolean>;
};

function DeleteDialog({ open, name, onClose, onConfirm }: DeleteDialogProps) {
  const { t } = useTranslation();
  return (
    <AlertDialog open={open} onOpenChange={(next) => !next && onClose()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{t("instances.delete.title", { name })}</AlertDialogTitle>
          <AlertDialogDescription>{t("instances.delete.description")}</AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>{t("common.cancel")}</AlertDialogCancel>
          <AlertDialogAction variant="destructive" onClick={() => void onConfirm()}>
            {t("instances.delete.confirm")}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
