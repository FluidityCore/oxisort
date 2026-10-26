import type { TFunction } from "i18next";
import { CircleAlert, CircleCheck, CircleDashed, CircleSlash } from "lucide-react";
import { useTranslation } from "react-i18next";

import type { ItemState, ItemStatus } from "@/bindings";
import { ProcessLog } from "@/components/ProcessLog";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import type { SteamCmdDownload } from "@/hooks/useSteamCmdDownload";

/** Live log and per-mod result of a SteamCMD download, with a way to cancel it. */
export function SteamCmdDialog({ download }: { download: SteamCmdDownload }) {
  const { t } = useTranslation();
  const { open, running, status, names, cancel, close } = download;
  return (
    // A running download can't be dismissed, so its result is never missed.
    <Dialog open={open} onOpenChange={(next) => !next && !running && close()}>
      <DialogContent className="sm:max-w-2xl" showCloseButton={!running}>
        <DialogHeader>
          <DialogTitle>{t("steamcmd.dialog.title")}</DialogTitle>
          <DialogDescription>{describePhase(t, status?.phase, status?.error)}</DialogDescription>
        </DialogHeader>
        <ul className="flex max-h-48 flex-col gap-1 overflow-y-auto" data-testid="steamcmd-items">
          {status?.items.map((item) => (
            <ItemRow key={item.id} item={item} name={names[item.id]} />
          ))}
        </ul>
        <ProcessLog lines={status?.log ?? []} program="SteamCMD" testId="steamcmd-log" />
        <DialogFooter>
          {running ? (
            <Button variant="outline" onClick={cancel}>
              {t("common.cancel")}
            </Button>
          ) : (
            <Button onClick={close}>{t("steamcmd.dialog.done")}</Button>
          )}
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

function describePhase(
  t: TFunction,
  phase: string | undefined,
  error: string | null | undefined,
): string {
  if (error) return t("steamcmd.phase.error", { error });
  switch (phase) {
    case "Running":
      return t("steamcmd.phase.running");
    case "Cancelled":
      return t("steamcmd.phase.cancelled");
    default:
      return t("steamcmd.phase.finished");
  }
}

function ItemRow({ item, name }: { item: ItemStatus; name: string | undefined }) {
  const { t } = useTranslation();
  return (
    <li
      className="flex items-center gap-2 text-sm"
      data-testid="steamcmd-item"
      data-item-id={item.id}
      data-state={item.state}
    >
      <StateIcon state={item.state} />
      <span className="min-w-0 flex-1 truncate" title={item.id}>
        {name ?? item.id}
      </span>
      <span className={item.state === "Failed" ? "text-destructive" : "text-muted-foreground"}>
        {t(`steamcmd.state.${item.state}`)}
        {item.detail && `: ${item.detail}`}
      </span>
    </li>
  );
}

function StateIcon({ state }: { state: ItemState }) {
  const className = "size-4 shrink-0";
  switch (state) {
    case "Downloaded":
      return <CircleCheck className={className} />;
    case "Failed":
      return <CircleAlert className={`${className} text-destructive`} />;
    case "Skipped":
      return <CircleSlash className={className} />;
    case "Pending":
      return <CircleDashed className={className} />;
  }
}
