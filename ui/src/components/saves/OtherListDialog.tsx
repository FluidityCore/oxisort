import { LoaderCircle } from "lucide-react";
import { useTranslation } from "react-i18next";

import type { OtherList_Serialize } from "@/bindings";
import { SnapshotCompare } from "@/components/history/SnapshotCompare";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import type { OtherListPicker } from "@/hooks/useOtherListPicker";
import { cn } from "@/lib/utils";

type PickerProps = { picker: OtherListPicker };

/** The game's saves and servers: pick one, see how the lists differ, then import or write. */
export function OtherListDialog({ picker }: PickerProps) {
  const { t } = useTranslation();
  const importing = picker.mode === "import";
  return (
    <Dialog open={picker.open} onOpenChange={(open) => !open && picker.close()}>
      <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>
            {t(importing ? "lastSave.picker.importTitle" : "lastSave.picker.saveTitle")}
          </DialogTitle>
          <DialogDescription>
            {t(importing ? "lastSave.picker.importHelp" : "lastSave.picker.saveHelp")}
          </DialogDescription>
        </DialogHeader>
        <ListChoices picker={picker} />
        <PickedChanges picker={picker} />
        <DialogFooter>
          <Button variant="outline" onClick={picker.close}>
            {t("common.cancel")}
          </Button>
          <Button disabled={picker.mods.status !== "ok" || !picker.picked} onClick={picker.confirm}>
            {t(importing ? "lastSave.picker.import" : "lastSave.picker.save")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

function Pending({ text }: { text: string }) {
  return (
    <p className="flex items-center gap-2 text-sm text-muted-foreground">
      <LoaderCircle className="size-4 animate-spin" aria-hidden /> {text}
    </p>
  );
}

function ListChoices({ picker }: PickerProps) {
  const { t } = useTranslation();
  const { lists } = picker;
  if (lists.status === "loading") return <Pending text={t("lastSave.picker.loading")} />;
  if (lists.status === "error") {
    return (
      <p role="alert" className="text-sm text-destructive">
        {lists.message}
      </p>
    );
  }
  if (lists.data.length === 0) {
    return <p className="text-sm text-muted-foreground">{t("lastSave.picker.empty")}</p>;
  }
  const saves = lists.data.filter((list) => list.kind === "Save");
  const servers = lists.data.filter((list) => list.kind === "Server");
  return (
    <div className="flex flex-col gap-3">
      <ListGroup title={t("lastSave.picker.saves")} lists={saves} picker={picker} />
      <ListGroup title={t("lastSave.picker.servers")} lists={servers} picker={picker} />
    </div>
  );
}

type ListGroupProps = PickerProps & { title: string; lists: OtherList_Serialize[] };

function ListGroup({ title, lists, picker }: ListGroupProps) {
  if (lists.length === 0) return null;
  return (
    <section aria-label={title} className="flex flex-col gap-1">
      <h3 className="text-xs font-medium text-muted-foreground">{title}</h3>
      <ul className="max-h-48 overflow-y-auto rounded-lg border p-1">
        {lists.map((list) => (
          <li key={list.path}>
            <ListRow list={list} picker={picker} />
          </li>
        ))}
      </ul>
    </section>
  );
}

function ListRow({ list, picker }: PickerProps & { list: OtherList_Serialize }) {
  const { i18n } = useTranslation();
  const picked = picker.picked?.path === list.path;
  const date = list.modified ? new Date(list.modified * 1000).toLocaleString(i18n.language) : "";
  return (
    <button
      type="button"
      aria-pressed={picked}
      data-testid="other-list"
      onClick={() => void picker.pick(list)}
      className={cn(
        "flex w-full items-center justify-between gap-3 rounded px-2 py-1.5 text-left text-sm hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none",
        picked && "bg-primary/15",
      )}
    >
      <span className="min-w-0 truncate font-medium">{list.name}</span>
      <span className="shrink-0 text-xs text-muted-foreground">
        {[list.mode, date].filter(Boolean).join(" · ")}
      </span>
    </button>
  );
}

function PickedChanges({ picker }: PickerProps) {
  const { t } = useTranslation();
  const { picked, mods } = picker;
  if (!picked) return null;
  if (mods.status === "loading") return <Pending text={t("lastSave.picker.reading")} />;
  if (mods.status === "error") {
    return (
      <p role="alert" className="text-sm text-destructive">
        {mods.message}
      </p>
    );
  }
  const importing = picker.mode === "import";
  return (
    <SnapshotCompare
      from={importing ? picker.current : mods.data}
      to={importing ? mods.data : picker.current}
      mods={picker.installed}
      title={t(importing ? "lastSave.picker.importChanges" : "lastSave.picker.saveChanges", {
        name: picked.name,
      })}
    />
  );
}
