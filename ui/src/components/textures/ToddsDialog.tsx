import type { TFunction } from "i18next";
import { useTranslation } from "react-i18next";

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
  const { t } = useTranslation();
  const { open, running, status, cancel, close } = run;
  const clean = status?.preset === "Clean";
  return (
    // A running todds can't be dismissed, so its result is never missed.
    <Dialog open={open} onOpenChange={(next) => !next && !running && close()}>
      <DialogContent className="sm:max-w-2xl" showCloseButton={!running}>
        <DialogHeader>
          <DialogTitle>
            {clean ? t("textures.dialog.titleClean") : t("textures.dialog.titleOptimize")}
            {status?.dry_run && t("textures.dialog.dryRun")}
          </DialogTitle>
          <DialogDescription data-testid="todds-summary">{describe(t, run)}</DialogDescription>
        </DialogHeader>
        <ProcessLog lines={status?.log ?? []} program="todds" testId="todds-log" />
        <DialogFooter>
          {running ? (
            <Button variant="outline" onClick={cancel}>
              {t("common.cancel")}
            </Button>
          ) : (
            <Button onClick={close}>{t("textures.dialog.done")}</Button>
          )}
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

function describe(t: TFunction, { status }: ToddsRun): string {
  if (!status) return "";
  const mods = t("textures.summary.mods", { count: status.mods });
  if (status.error) return t("textures.summary.failed", { error: status.error });
  switch (status.phase) {
    case "Running":
      return t("textures.summary.running", { mods });
    case "Cancelled":
      return t("textures.summary.cancelled");
    default:
      return t(status.dry_run ? "textures.summary.dryRunFinished" : "textures.summary.finished", {
        mods,
      });
  }
}
