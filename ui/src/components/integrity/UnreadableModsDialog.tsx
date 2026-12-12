import { useState } from "react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import type { GameTerms } from "@/bindings";
import { manifestName } from "@/lib/gameTerms";
import { isUnreadableDeletable, scanIssueText } from "@/lib/integrity";
import type { GamePaths, ScanIssue } from "@/lib/types";

type UnreadableModsDialogProps = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  issues: ScanIssue[];
  /** How the game names a mod's manifest and id. */
  terms: GameTerms;
  roots: GamePaths["mod_roots"];
  /** How many unreadable folders the user ignores. */
  ignoredCount: number;
  onIgnore: (paths: string[]) => void;
  onShowIgnored: () => void;
  /** Asks to delete the mod folders of these paths. */
  onDelete: (paths: string[]) => void;
};

/** Folders the scan couldn't read as mods, to ignore or delete. */
export function UnreadableModsDialog(props: UnreadableModsDialogProps) {
  const { t } = useTranslation();
  const { open, onOpenChange, issues, terms, roots, ignoredCount } = props;
  const names = { manifest: manifestName(terms), idLabel: terms.id_field };
  const [selected, setSelected] = useState<string[]>([]);
  const chosen = selected.filter((path) => issues.some((issue) => issue.path === path));
  const deletable = chosen.filter((path) => isUnreadableDeletable(path, roots));
  const toggle = (path: string, on: boolean) =>
    setSelected((now) => (on ? [...now, path] : now.filter((found) => found !== path)));
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-3xl">
        <DialogHeader>
          <DialogTitle>{t("integrity.unreadable.title")}</DialogTitle>
          <DialogDescription>{t("integrity.unreadable.description", names)}</DialogDescription>
        </DialogHeader>
        {issues.length === 0 && (
          <p className="text-sm text-muted-foreground">{t("integrity.unreadable.none")}</p>
        )}
        <ul className="flex min-w-0 flex-col gap-1" data-testid="unreadable-list">
          {issues.map((issue) => (
            <li
              key={issue.path}
              className="flex items-start gap-2 text-xs"
              data-testid="unreadable-row"
            >
              <Checkbox
                className="mt-0.5"
                checked={chosen.includes(issue.path)}
                aria-label={t("integrity.unreadable.select", { path: issue.path })}
                onCheckedChange={(next) => toggle(issue.path, next === true)}
              />
              <div className="min-w-0 flex-1">
                <p className="break-all">{issue.path}</p>
                <p className="text-muted-foreground">{scanIssueText(issue, terms)}</p>
              </div>
              <Button variant="ghost" size="xs" onClick={() => props.onIgnore([issue.path])}>
                {t("integrity.unreadable.ignore")}
              </Button>
            </li>
          ))}
        </ul>
        <div className="flex flex-wrap items-center gap-2">
          {ignoredCount > 0 && (
            <Button variant="ghost" size="sm" onClick={props.onShowIgnored}>
              {t("integrity.unreadable.showIgnored", { count: ignoredCount })}
            </Button>
          )}
          <Button
            variant="outline"
            size="sm"
            className="ml-auto"
            disabled={chosen.length === 0}
            onClick={() => props.onIgnore(chosen)}
          >
            {t("integrity.unreadable.ignoreSelected", { count: chosen.length })}
          </Button>
          <Button
            variant="destructive"
            size="sm"
            disabled={deletable.length === 0}
            title={
              deletable.length < chosen.length ? t("integrity.unreadable.protected") : undefined
            }
            onClick={() => props.onDelete(deletable)}
          >
            {t("integrity.delete.button", { count: deletable.length })}
          </Button>
        </div>
      </DialogContent>
    </Dialog>
  );
}
