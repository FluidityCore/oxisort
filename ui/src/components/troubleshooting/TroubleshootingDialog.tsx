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
import {
  TroubleshootingRow,
  TroubleshootingSection,
} from "@/components/troubleshooting/TroubleshootingRow";
import type { useTroubleshooting } from "@/hooks/useTroubleshooting";
import { resetTexts } from "@/lib/configResets";

type TroubleshootingDialogProps = { troubleshooting: ReturnType<typeof useTroubleshooting> };

/** Resets the game's config files, runs the Steam fixes or opens the config folder. */
export function TroubleshootingDialog({ troubleshooting }: TroubleshootingDialogProps) {
  const { t } = useTranslation();
  const { open, setOpen, resets, canVerifyFiles, request } = troubleshooting;
  return (
    <>
      <Dialog open={open} onOpenChange={setOpen}>
        <DialogContent className="flex max-h-[calc(100vh-4rem)] flex-col gap-6 sm:max-w-3xl">
          <DialogHeader className="flex-row items-start justify-between gap-6 pr-8">
            <div className="flex flex-col gap-1">
              <DialogTitle className="text-xl font-semibold">
                {t("troubleshooting.dialog.title")}
              </DialogTitle>
              <DialogDescription className="max-w-[60ch]">
                {t("troubleshooting.dialog.description")}
              </DialogDescription>
            </div>
            <Button variant="ghost" size="sm" onClick={troubleshooting.openConfigFolder}>
              <FolderOpen /> {t("troubleshooting.dialog.openConfigFolder")}
            </Button>
          </DialogHeader>
          <div className="-mr-2 flex min-h-0 flex-col gap-8 overflow-y-auto pr-2">
            <TroubleshootingSection
              id="troubleshooting-config"
              title={t("troubleshooting.dialog.configTitle")}
            >
              {resets?.map((reset) => (
                <ResetOption key={reset.id} reset={reset} onRequest={request} />
              ))}
              {resets?.length === 0 && (
                <li className="py-3 text-sm text-muted-foreground">
                  {t("troubleshooting.dialog.noResets")}
                </li>
              )}
              {canVerifyFiles && <VerifyOption onVerify={troubleshooting.verifyFiles} />}
            </TroubleshootingSection>
            {canVerifyFiles && <SteamUtilities steam={troubleshooting.steam} />}
          </div>
        </DialogContent>
      </Dialog>
      <ConfirmResetDialog troubleshooting={troubleshooting} />
    </>
  );
}

type ResetOptionProps = { reset: ConfigResetInfo; onRequest: (reset: ConfigResetInfo) => void };

function ResetOption({ reset, onRequest }: ResetOptionProps) {
  useTranslation();
  const texts = resetTexts(reset.id);
  return (
    <TroubleshootingRow
      label={texts.label}
      description={texts.description}
      action={
        <Button variant="outline" size="sm" onClick={() => onRequest(reset)}>
          <Trash2 /> {texts.button}
        </Button>
      }
    />
  );
}

/** Asks Steam to check the game's files; nothing is deleted. */
function VerifyOption({ onVerify }: { onVerify: () => void }) {
  const { t } = useTranslation();
  return (
    <TroubleshootingRow
      label={t("troubleshooting.dialog.verifyLabel")}
      description={t("troubleshooting.dialog.verifyDescription")}
      action={
        <Button variant="outline" size="sm" onClick={onVerify}>
          <ShieldCheck /> {t("troubleshooting.dialog.verifyFiles")}
        </Button>
      }
    />
  );
}

function ConfirmResetDialog({ troubleshooting }: TroubleshootingDialogProps) {
  const { t } = useTranslation();
  const { pending, confirm, cancel } = troubleshooting;
  return (
    <AlertDialog open={pending !== null} onOpenChange={(next) => !next && cancel()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{pending ? resetTexts(pending.id).confirm : ""}</AlertDialogTitle>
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
