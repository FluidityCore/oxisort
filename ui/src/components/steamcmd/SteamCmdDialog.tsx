import { CircleAlert, CircleCheck, CircleDashed, CircleSlash } from "lucide-react";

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
  const { open, running, status, names, cancel, close } = download;
  return (
    // A running download can't be dismissed, so its result is never missed.
    <Dialog open={open} onOpenChange={(next) => !next && !running && close()}>
      <DialogContent className="sm:max-w-2xl" showCloseButton={!running}>
        <DialogHeader>
          <DialogTitle>Download with SteamCMD</DialogTitle>
          <DialogDescription>{describePhase(status?.phase, status?.error)}</DialogDescription>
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
              Cancel
            </Button>
          ) : (
            <Button onClick={close}>Done</Button>
          )}
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

function describePhase(phase: string | undefined, error: string | null | undefined): string {
  if (error) return `SteamCMD couldn't run: ${error}`;
  switch (phase) {
    case "Running":
      return "Downloading… Mods are linked into the game's mods folder when it ends.";
    case "Cancelled":
      return "Download cancelled.";
    default:
      return "Download finished.";
  }
}

const STATE_LABELS: Record<ItemState, string> = {
  Pending: "Waiting",
  Downloaded: "Downloaded",
  Failed: "Failed",
  Skipped: "Skipped",
};

function ItemRow({ item, name }: { item: ItemStatus; name: string | undefined }) {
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
        {STATE_LABELS[item.state]}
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
