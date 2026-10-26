import { CircleCheck, CloudDownload, ExternalLink, LoaderCircle } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import type { Replacements } from "@/hooks/useReplacements";
import type { ModReplacement, ReplacementsInfo } from "@/lib/types";

type ReplacementsDialogProps = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  replacements: Replacements;
};

/** Installed mods the "Use This Instead" database replaces, and the database itself. */
export function ReplacementsDialog({ open, onOpenChange, replacements }: ReplacementsDialogProps) {
  const { t } = useTranslation();
  const { info, list, updating, update, openPage } = replacements;
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>{t("replacements.dialog.title")}</DialogTitle>
          <DialogDescription>{t("replacements.dialog.description")}</DialogDescription>
        </DialogHeader>
        <DatabaseStatus info={info} updating={updating} onUpdate={() => void update()} />
        {list.length === 0 ? (
          <p className="flex items-center gap-2 py-4 text-sm text-muted-foreground">
            <CircleCheck className="size-4" />
            {info
              ? t("replacements.dialog.noneInstalled")
              : t("replacements.dialog.downloadToLook")}
          </p>
        ) : (
          <ul className="max-h-96 divide-y overflow-y-auto" data-testid="replacements-list">
            {list.map((entry) => (
              <ReplacementRow key={entry.mod_id} entry={entry} onOpenPage={openPage} />
            ))}
          </ul>
        )}
        <p className="text-xs text-muted-foreground">{t("replacements.dialog.credit")}</p>
      </DialogContent>
    </Dialog>
  );
}

type DatabaseStatusProps = {
  info: ReplacementsInfo | null;
  updating: boolean;
  onUpdate: () => void;
};

function DatabaseStatus({ info, updating, onUpdate }: DatabaseStatusProps) {
  const { t, i18n } = useTranslation();
  const date = info ? new Date(info.downloaded_at * 1000).toLocaleDateString(i18n.language) : null;
  return (
    <div className="flex items-center gap-3 text-sm">
      <p className="flex-1 text-muted-foreground" data-testid="replacements-status">
        {info
          ? t("replacements.status.summary", { count: info.count, date })
          : t("replacements.status.none")}
      </p>
      <Button variant="outline" size="sm" onClick={onUpdate} disabled={updating}>
        {updating ? <LoaderCircle className="animate-spin" /> : <CloudDownload />}
        {info ? t("replacements.status.update") : t("replacements.status.download")}
      </Button>
    </div>
  );
}

type ReplacementRowProps = { entry: ModReplacement; onOpenPage: (modId: string) => Promise<void> };

function ReplacementRow({ entry, onOpenPage }: ReplacementRowProps) {
  const { t } = useTranslation();
  return (
    <li className="flex items-center gap-3 py-2 text-sm" data-testid="replacement-entry">
      <div className="min-w-0 flex-1">
        <p className="truncate font-medium">{entry.mod_name}</p>
        <p className="truncate text-xs text-muted-foreground">
          {t("replacements.row.use", { name: entry.replacement_name })}
        </p>
      </div>
      {entry.installed && <Badge variant="secondary">{t("replacements.row.installed")}</Badge>}
      {entry.has_page && (
        <Button variant="outline" size="sm" onClick={() => void onOpenPage(entry.mod_id)}>
          <ExternalLink /> {t("replacements.row.openPage")}
        </Button>
      )}
    </li>
  );
}
