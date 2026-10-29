import { FolderOpen, ShieldCheck, Trash2 } from "lucide-react";
import { useTranslation } from "react-i18next";

import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import type { ConfigResetInfo } from "@/bindings";
import { SteamUtilities } from "@/components/troubleshooting/SteamUtilities";
import type { useTroubleshooting } from "@/hooks/useTroubleshooting";

type TroubleshootingDialogProps = { troubleshooting: ReturnType<typeof useTroubleshooting> };

/** Resets the game's config files, runs the Steam fixes or opens the config folder. */
export function TroubleshootingDialog({ troubleshooting }: TroubleshootingDialogProps) {
  const { t } = useTranslation();
  const { open, setOpen, resets, canVerifyFiles, request } = troubleshooting;
  return (
    <>
      <Dialog open={open} onOpenChange={setOpen}>
        <DialogContent className="sm:max-w-xl">
          <DialogHeader>
            <DialogTitle>{t("troubleshooting.dialog.title")}</DialogTitle>
            <DialogDescription>{t("troubleshooting.dialog.description")}</DialogDescription>
          </DialogHeader>
          <ul className="flex flex-col gap-3">
            {resets?.map((reset) => (
              <ResetOption key={reset.id} reset={reset} onRequest={request} />
            ))}
          </ul>
          {resets?.length === 0 && (
            <p className="text-sm text-muted-foreground">{t("troubleshooting.dialog.noResets")}</p>
          )}
          <div className="flex flex-wrap gap-2">
            {canVerifyFiles && (
              <Button variant="outline" onClick={troubleshooting.verifyFiles}>
                <ShieldCheck /> {t("troubleshooting.dialog.verifyFiles")}
              </Button>
            )}
            <Button variant="outline" onClick={troubleshooting.openConfigFolder}>
              <FolderOpen /> {t("troubleshooting.dialog.openConfigFolder")}
            </Button>
          </div>
          {canVerifyFiles && <SteamUtilities steam={troubleshooting.steam} />}
        </DialogContent>
      </Dialog>
      <ConfirmResetDialog troubleshooting={troubleshooting} />
    </>
  );
}

type ResetOptionProps = { reset: ConfigResetInfo; onRequest: (reset: ConfigResetInfo) => void };

function ResetOption({ reset, onRequest }: ResetOptionProps) {
  const { t } = useTranslation();
  return (
    <li className="flex items-start gap-3 text-sm">
      <div className="min-w-0 flex-1">
        <p className="font-medium">{reset.label}</p>
        <p className="text-xs text-muted-foreground">{reset.description}</p>
      </div>
      <Button variant="outline" size="sm" onClick={() => onRequest(reset)}>
        <Trash2 /> {t("troubleshooting.reset", { label: reset.label.toLowerCase() })}
      </Button>
    </li>
  );
}

function ConfirmResetDialog({ troubleshooting }: TroubleshootingDialogProps) {
  const { t } = useTranslation();
  const { pending, confirm, cancel } = troubleshooting;
  return (
    <AlertDialog open={pending !== null} onOpenChange={(next) => !next && cancel()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>
            {t("troubleshooting.confirm.title", { label: pending?.label.toLowerCase() })}
          </AlertDialogTitle>
          <AlertDialogDescription>
            {t("troubleshooting.confirm.files", { count: pending?.files.length ?? 0 })}
          </AlertDialogDescription>
        </AlertDialogHeader>
        <ul className="max-h-48 overflow-y-auto text-sm" data-testid="reset-files">
          {pending?.files.map((file) => (
            <li key={file}>{file}</li>
          ))}
        </ul>
        <AlertDialogFooter>
          <AlertDialogCancel onClick={cancel}>{t("common.cancel")}</AlertDialogCancel>
          <AlertDialogAction onClick={confirm}>
            {t("troubleshooting.confirm.moveToTrash")}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
