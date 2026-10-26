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
import type { ToddsRun } from "@/hooks/useToddsRun";

/** Live log of a todds run, with a way to cancel it. */
export function ToddsDialog({ run }: { run: ToddsRun }) {
  const { open, running, status, cancel, close } = run;
  const clean = status?.preset === "Clean";
  return (
    // A running todds can't be dismissed, so its result is never missed.
    <Dialog open={open} onOpenChange={(next) => !next && !running && close()}>
      <DialogContent className="sm:max-w-2xl" showCloseButton={!running}>
        <DialogHeader>
          <DialogTitle>
            {clean ? "Delete optimized textures" : "Optimize textures"}
            {status?.dry_run && " (dry run)"}
          </DialogTitle>
          <DialogDescription data-testid="todds-summary">{describe(run)}</DialogDescription>
        </DialogHeader>
        <ProcessLog lines={status?.log ?? []} program="todds" testId="todds-log" />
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

function describe({ status }: ToddsRun): string {
  if (!status) return "";
  const mods = `${status.mods} ${status.mods === 1 ? "mod" : "mods"}`;
  if (status.error) return `todds failed: ${status.error}`;
  switch (status.phase) {
    case "Running":
      return `Working on ${mods}…`;
    case "Cancelled":
      return "Cancelled.";
    default:
      return status.dry_run ? `Dry run finished for ${mods}.` : `Finished ${mods}.`;
  }
}
