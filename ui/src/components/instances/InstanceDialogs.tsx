import { useState, type FormEvent } from "react";
import { useTranslation } from "react-i18next";

import { instanceSeed, listOrigin, type InstanceStart } from "@/lib/instanceSeed";
import { ListSourceFields, type ListSource } from "@/components/instances/ListSourceFields";
import { SeparateVersionFields } from "@/components/instances/SeparateVersionFields";
import { useSeparateVersion, type SeparateVersionEditor } from "@/hooks/useSeparateVersion";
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
import { EditInstanceDialog } from "@/components/instances/EditInstanceDialog";
import type { ListOrigin } from "@/bindings";
import type { InstancesApi } from "@/hooks/useInstances";

/** How the name dialog starts an instance: one of the plain starts, or from a list. */
type Start = InstanceStart | "List";

export type InstanceDialog = "new" | "clone" | "edit" | "delete" | null;

type InstanceDialogsProps = {
  gameId: string;
  instances: InstancesApi;
  open: InstanceDialog;
  onClose: () => void;
  targetKey?: string;
};

/** The dialogs of the instance menu. The name dialogs remount when opened, so their fields start fresh. */
export function InstanceDialogs({
  gameId,
  instances,
  open,
  onClose,
  targetKey = gameId,
}: InstanceDialogsProps) {
  const { actions, error } = instances;
  const current = instances.instances.find((item) => item.key === targetKey);
  const name = current?.name ?? "";
  const naming = open === "new" || open === "clone";
  return (
    <>
      <NameDialog
        key={`${open}-${targetKey}`}
        open={naming}
        gameId={targetKey}
        cloning={open === "clone"}
        error={error}
        onClose={onClose}
        onSubmit={(value, start, version) =>
          actions.create(value, instanceSeed(start, targetKey, version))
        }
        onSubmitList={(value, origin) => actions.createFromList(value, targetKey, origin)}
      />
      {open === "edit" && current && (
        <EditInstanceDialog instance={current} instances={instances} onClose={onClose} />
      )}
      <DeleteDialog
        open={open === "delete"}
        name={name}
        onClose={onClose}
        error={error}
        onConfirm={() => actions.remove(targetKey)}
      />
    </>
  );
}

type NameDialogProps = {
  gameId: string;
  open: boolean;
  error: string | null;
  onClose: () => void;
  /** Resolves to whether it worked; the dialog closes only then. */
  onSubmit: (
    name: string,
    start: InstanceStart,
    version: SeparateVersionEditor,
  ) => Promise<boolean>;
  /** Like `onSubmit`, for an instance whose list comes from `origin`. */
  onSubmitList: (name: string, origin: ListOrigin) => Promise<boolean>;
  cloning?: boolean;
};

function NameDialog({ open, onClose, ...props }: NameDialogProps) {
  return (
    <Dialog open={open} onOpenChange={(next) => !next && onClose()}>
      <DialogContent>
        <NameForm {...props} onClose={onClose} />
      </DialogContent>
    </Dialog>
  );
}

function useNameForm({
  gameId,
  onClose,
  onSubmit,
  onSubmitList,
  cloning = false,
}: Omit<NameDialogProps, "open">) {
  const [name, setName] = useState("");
  const [start, setStart] = useState<Start>(cloning ? "Clone" : "Empty");
  const [source, setSource] = useState<ListSource>({ kind: "Link", text: "" });
  const [saving, setSaving] = useState(false);
  const version = useSeparateVersion(gameId);
  const origin = start === "List" ? listOrigin(source.kind, source.text) : null;
  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setSaving(true);
    try {
      const done =
        start === "List"
          ? origin !== null && (await onSubmitList(name, origin))
          : await onSubmit(name, start, version);
      if (done) onClose();
    } finally {
      setSaving(false);
    }
  };
  const ready = start !== "List" || origin !== null;
  return { name, setName, start, setStart, source, setSource, ready, saving, version, submit };
}

function NameForm(props: Omit<NameDialogProps, "open">) {
  const { t } = useTranslation();
  const { error, onClose, cloning } = props;
  const { name, setName, start, setStart, source, setSource, ready, saving, version, submit } =
    useNameForm(props);
  const fromList = start === "List";
  return (
    <form onSubmit={(event) => void submit(event)} className="flex flex-col gap-3">
      <DialogHeader>
        <DialogTitle>{t("instances.new.title")}</DialogTitle>
        <DialogDescription>{t("instances.new.description")}</DialogDescription>
      </DialogHeader>
      <Input
        autoFocus
        value={name}
        onChange={(e) => setName(e.target.value)}
        aria-label={t("instances.name")}
        aria-invalid={error !== null}
      />
      {!cloning && !version.enabled && <StartChoice value={start} onChange={setStart} />}
      {fromList && <ListSourceFields value={source} onChange={setSource} />}
      {!cloning && !fromList && <SeparateVersionFields editor={version} />}
      {error && <p className="text-sm text-destructive">{error}</p>}
      <NameDialogFooter onClose={onClose} saving={saving || !ready} />
    </form>
  );
}

const STARTS: Start[] = ["Empty", "Paths", "Clone", "List"];

function NameDialogFooter({
  onClose,
  saving,
}: Pick<NameDialogProps, "onClose"> & { saving: boolean }) {
  const { t } = useTranslation();
  return (
    <DialogFooter>
      <Button type="button" variant="outline" onClick={onClose}>
        {t("common.cancel")}
      </Button>
      <Button type="submit" disabled={saving}>
        {t("instances.new.confirm")}
      </Button>
    </DialogFooter>
  );
}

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
  error: string | null;
};

function DeleteDialog({ open, name, onClose, onConfirm, error }: DeleteDialogProps) {
  const { t } = useTranslation();
  return (
    <AlertDialog open={open} onOpenChange={(next) => !next && onClose()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{t("instances.delete.title", { name })}</AlertDialogTitle>
          <AlertDialogDescription>
            {t("instances.delete.description")} {t("instances.separate.deleteData")}
          </AlertDialogDescription>
        </AlertDialogHeader>
        {error && <p className="text-sm text-destructive">{error}</p>}
        <AlertDialogFooter>
          <AlertDialogCancel>{t("common.cancel")}</AlertDialogCancel>
          <AlertDialogAction
            variant="destructive"
            onClick={(event) => {
              event.preventDefault();
              void onConfirm().then((done) => {
                if (done) onClose();
              });
            }}
          >
            {t("instances.delete.confirm")}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
