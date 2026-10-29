import { Trash2, X } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import type { WorkshopDownloads } from "@/hooks/useWorkshopDownloads";

/**
 * The items waiting to be downloaded from the Workshop: add more by id or page
 * URL, take items off, and download the list with Steam or SteamCMD.
 */
export function DownloadListDialog({ downloads }: { downloads: WorkshopDownloads }) {
  const { t } = useTranslation();
  const { open, setOpen, entries } = downloads;
  const empty = entries.length === 0;
  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogContent className="sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>{t("workshop.downloads.title")}</DialogTitle>
          <DialogDescription>{t("workshop.downloads.description")}</DialogDescription>
        </DialogHeader>
        <AddById downloads={downloads} />
        <ul className="flex max-h-64 flex-col gap-1 overflow-y-auto" data-testid="download-items">
          {entries.map((entry) => (
            <li
              key={entry.id}
              className="flex items-center gap-2 text-sm"
              data-testid="download-item"
              data-item-id={entry.id}
            >
              <span className="min-w-0 flex-1 truncate" title={entry.id}>
                {entry.name || entry.id}
              </span>
              {entry.installed && (
                <Badge variant="secondary">{t("workshop.downloads.installed")}</Badge>
              )}
              <Button
                variant="ghost"
                size="icon-sm"
                aria-label={t("workshop.downloads.remove", { name: entry.name || entry.id })}
                onClick={() => void downloads.remove([entry.id])}
              >
                <X />
              </Button>
            </li>
          ))}
        </ul>
        {empty && <p className="text-sm text-muted-foreground">{t("workshop.downloads.empty")}</p>}
        <DialogFooter className="flex-wrap">
          <Button variant="outline" disabled={empty} onClick={() => void downloads.clear()}>
            <Trash2 /> {t("workshop.downloads.clear")}
          </Button>
          {downloads.steamcmdSupported && (
            <Button
              variant="outline"
              disabled={empty}
              onClick={() => void downloads.downloadWithSteamCmd()}
            >
              {t("workshop.downloads.withSteamCmd", { count: entries.length })}
            </Button>
          )}
          <Button disabled={empty} onClick={() => void downloads.downloadWithSteam()}>
            {t("workshop.downloads.withSteam", { count: entries.length })}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

/** Adds an item id or Workshop page URL; a collection adds its items. */
function AddById({ downloads }: { downloads: WorkshopDownloads }) {
  const { t } = useTranslation();
  const [input, setInput] = useState("");
  const [onlyMissing, setOnlyMissing] = useState(false);
  const submit = async () => {
    if (await downloads.add(input.trim(), onlyMissing)) setInput("");
  };
  return (
    <form
      className="flex flex-wrap items-center gap-2"
      onSubmit={(event) => {
        event.preventDefault();
        void submit();
      }}
    >
      <Input
        className="min-w-0 flex-1"
        value={input}
        placeholder={t("workshop.downloads.placeholder")}
        aria-label={t("workshop.downloads.input")}
        onChange={(event) => setInput(event.target.value)}
      />
      <label className="flex items-center gap-1.5 text-sm">
        <Checkbox
          checked={onlyMissing}
          onCheckedChange={(checked) => setOnlyMissing(checked === true)}
        />
        {t("workshop.downloads.onlyMissing")}
      </label>
      <Button type="submit" disabled={input.trim() === ""}>
        {t("workshop.downloads.add")}
      </Button>
    </form>
  );
}
