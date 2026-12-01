import { CircleCheck, LoaderCircle } from "lucide-react";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";

import { commands, type FileConflict } from "@/bindings";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { describeError } from "@/lib/messages";

type FileConflictsDialogProps = {
  gameId: string;
  /** The active list, in load order. */
  active: string[];
  open: boolean;
  onOpenChange: (open: boolean) => void;
};

type Found = { status: "loading" } | { status: "error"; message: string } | FileConflict[];

/**
 * The files several active mods provide at the same path, and which mod's copy the game uses.
 * Mount it only while open: it looks for conflicts once, when it mounts.
 */
export function FileConflictsDialog({
  gameId,
  active,
  open,
  onOpenChange,
}: FileConflictsDialogProps) {
  const { t } = useTranslation();
  const found = useFileConflicts(gameId, active);
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>{t("integrity.conflicts.title")}</DialogTitle>
          <DialogDescription>{t("integrity.conflicts.description")}</DialogDescription>
        </DialogHeader>
        <ConflictList found={found} />
      </DialogContent>
    </Dialog>
  );
}

function useFileConflicts(gameId: string, active: string[]): Found {
  const [found, setFound] = useState<Found>({ status: "loading" });
  // The list as it was when the dialog opened: one scan, however often the parent renders.
  const [ids] = useState(active);
  useEffect(() => {
    let current = true;
    void commands.listFileConflicts(gameId, ids).then((result) => {
      if (!current) return;
      setFound(
        result.status === "ok"
          ? result.data
          : { status: "error", message: describeError(result.error) },
      );
    });
    return () => {
      current = false;
    };
  }, [gameId, ids]);
  return found;
}

function ConflictList({ found }: { found: Found }) {
  const { t } = useTranslation();
  if ("status" in found) {
    return found.status === "loading" ? (
      <p className="flex items-center gap-2 py-4 text-sm text-muted-foreground">
        <LoaderCircle className="size-4 animate-spin" />
        {t("integrity.conflicts.loading")}
      </p>
    ) : (
      <p className="py-4 text-sm text-destructive">{found.message}</p>
    );
  }
  if (found.length === 0) {
    return (
      <p className="flex items-center gap-2 py-4 text-sm text-muted-foreground">
        <CircleCheck className="size-4" />
        {t("integrity.conflicts.none")}
      </p>
    );
  }
  return (
    <ul className="max-h-96 divide-y overflow-y-auto" data-testid="file-conflicts">
      {found.map((conflict) => (
        <ConflictRow key={conflict.path} conflict={conflict} />
      ))}
    </ul>
  );
}

function ConflictRow({ conflict }: { conflict: FileConflict }) {
  const { t } = useTranslation();
  const winner = conflict.mods[conflict.mods.length - 1];
  const others = conflict.mods.slice(0, -1);
  return (
    <li className="flex flex-col gap-1 py-2 text-sm" data-path={conflict.path}>
      <code className="break-all font-mono text-xs">{conflict.path}</code>
      <span>
        {t("integrity.conflicts.winner", { mod: winner })}
        <span className="text-muted-foreground">
          {" "}
          {t("integrity.conflicts.overrides", { mods: others.join(", ") })}
        </span>
      </span>
    </li>
  );
}
