import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import type { DuplicateGroup } from "@/lib/integrity";
import { usePreferredModCopy } from "@/hooks/usePreferredModCopy";
import { describeError } from "@/lib/messages";
import { isDeletable } from "@/lib/modActions";
import { formatModified } from "@/lib/modDetails";
import { sourceLabel } from "@/lib/sourceLabel";
import type { FolderStats, Mod } from "@/lib/types";

type DuplicateModsDialogProps = {
  gameId: string;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  groups: DuplicateGroup[];
  /** Asks to delete the copies at these paths. */
  onDelete: (paths: string[]) => void;
};

/** Choose the copy to use independently of the folders selected for deletion. */
export function DuplicateModsDialog(props: DuplicateModsDialogProps) {
  const { t } = useTranslation();
  const { gameId, open, onOpenChange, groups, onDelete } = props;
  const { chosen, toggle } = useSelectedCopies(groups);
  const stats = useCopyStats(gameId, open, groups);
  const preference = usePreferredModCopy(gameId);
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-3xl">
        <DuplicateHeader empty={groups.length === 0} />
        <DuplicateGroups
          groups={groups}
          stats={stats}
          selected={chosen}
          onToggle={toggle}
          preference={preference}
        />
        <Button
          variant="destructive"
          className="self-end"
          disabled={chosen.length === 0}
          onClick={() => onDelete(chosen)}
        >
          {t("integrity.delete.button", { count: chosen.length })}
        </Button>
      </DialogContent>
    </Dialog>
  );
}

function useSelectedCopies(groups: DuplicateGroup[]) {
  const [selected, setSelected] = useState<string[]>([]);
  const paths = new Set(groups.flatMap((group) => group.copies.map((copy) => copy.path)));
  const chosen = selected.filter((path) => paths.has(path));
  const toggle = (path: string, on: boolean) =>
    setSelected((now) => (on ? [...now, path] : now.filter((found) => found !== path)));
  return { chosen, toggle };
}

type DuplicateGroupsProps = Pick<GroupProps, "stats" | "selected" | "onToggle"> & {
  groups: DuplicateGroup[];
  preference: ReturnType<typeof usePreferredModCopy>;
};

function DuplicateGroups({ groups, preference, ...props }: DuplicateGroupsProps) {
  return (
    <div className="flex min-w-0 flex-col gap-3" data-testid="duplicate-groups">
      {groups.map((group) => (
        <Group
          key={group.id}
          group={group}
          {...props}
          pending={preference.pending}
          onChoose={(path) => void preference.choose(group.id, path)}
        />
      ))}
    </div>
  );
}

function DuplicateHeader({ empty }: { empty: boolean }) {
  const { t } = useTranslation();
  return (
    <>
      <DialogHeader>
        <DialogTitle>{t("integrity.duplicates.title")}</DialogTitle>
        <DialogDescription>{t("integrity.duplicates.description")}</DialogDescription>
      </DialogHeader>
      {empty && <p className="text-sm text-muted-foreground">{t("integrity.duplicates.none")}</p>}
    </>
  );
}

type Stats = Record<string, FolderStats>;

/** When each copy's folder was last modified, measured while the panel is open. */
function useCopyStats(gameId: string, open: boolean, groups: DuplicateGroup[]): Stats {
  const [stats, setStats] = useState<Stats>({});
  useEffect(() => {
    if (!open || groups.length === 0) return;
    let current = true;
    const paths = groups.flatMap((group) => group.copies.map((copy) => copy.path));
    void commands.copyStats(gameId, paths).then((result) => {
      if (!current) return;
      if (result.status === "error") toast.error(describeError(result.error));
      else setStats(result.data);
    });
    return () => {
      current = false;
    };
  }, [gameId, open, groups]);
  return stats;
}

type GroupProps = {
  group: DuplicateGroup;
  stats: Stats;
  selected: string[];
  onToggle: (path: string, on: boolean) => void;
  pending: boolean;
  onChoose: (path: string) => void;
};

function Group({ group, stats, selected, onToggle, pending, onChoose }: GroupProps) {
  return (
    <section className="rounded-md border p-2" data-testid="duplicate-group" data-mod-id={group.id}>
      <h3 className="text-sm font-medium">
        {group.name} <span className="font-normal text-muted-foreground">{group.id}</span>
      </h3>
      <ul className="mt-1 flex flex-col gap-1">
        {group.copies.map((copy, i) => (
          <CopyRow
            key={copy.path}
            copy={copy}
            used={i === 0}
            modified={stats[copy.path]?.modified ?? null}
            checked={selected.includes(copy.path)}
            onToggle={onToggle}
            pending={pending}
            onChoose={onChoose}
          />
        ))}
      </ul>
    </section>
  );
}

type CopyRowProps = {
  copy: Mod;
  used: boolean;
  modified: number | null;
  checked: boolean;
  onToggle: (path: string, on: boolean) => void;
  pending: boolean;
  onChoose: (path: string) => void;
};

function CopyRow({ copy, used, modified, checked, onToggle, pending, onChoose }: CopyRowProps) {
  const { t } = useTranslation();
  const deletable = isDeletable(copy);
  return (
    <li className="flex items-start gap-2 text-xs" data-testid="duplicate-copy">
      <input
        type="radio"
        className="mt-0.5 accent-primary"
        name={`preferred-${copy.id.id}`}
        checked={used}
        disabled={pending}
        aria-label={t("integrity.duplicates.use", { path: copy.path })}
        onChange={() => onChoose(copy.path)}
      />
      <Checkbox
        className="mt-0.5"
        checked={checked}
        disabled={!deletable}
        title={deletable ? undefined : t("integrity.duplicates.protected")}
        aria-label={t("integrity.duplicates.select", { path: copy.path })}
        onCheckedChange={(next) => onToggle(copy.path, next === true)}
      />
      <div className="min-w-0 flex-1">
        <CopyMetadata copy={copy} used={used} modified={modified} />
        <p className="break-all text-muted-foreground">{copy.path}</p>
      </div>
    </li>
  );
}

function CopyMetadata({ copy, used, modified }: Pick<CopyRowProps, "copy" | "used" | "modified">) {
  const { t, i18n } = useTranslation();
  return (
    <div className="flex flex-wrap items-center gap-2">
      <Badge variant={used ? "secondary" : "outline"}>{sourceLabel(copy.source)}</Badge>
      {used && <span className="text-muted-foreground">{t("integrity.duplicates.used")}</span>}
      <span>
        {copy.version
          ? t("integrity.duplicates.version", { version: copy.version })
          : t("integrity.duplicates.noVersion")}
      </span>
      {modified !== null && (
        <span className="text-muted-foreground">
          {t("integrity.duplicates.modified", {
            date: formatModified(modified, i18n.language),
          })}
        </span>
      )}
    </div>
  );
}
