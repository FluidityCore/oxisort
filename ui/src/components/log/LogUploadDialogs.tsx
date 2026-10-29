import { Copy } from "lucide-react";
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
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import type { useLogUpload } from "@/hooks/useLogUpload";
import { copyText } from "@/lib/clipboard";

type Upload = ReturnType<typeof useLogUpload>;

/** Asks before the log goes to a third-party service, then shows the link. */
export function LogUploadDialogs({ upload }: { upload: Upload }) {
  const { t } = useTranslation();
  return (
    <>
      <AlertDialog open={upload.confirming} onOpenChange={(open) => !open && upload.cancel()}>
        <AlertDialogContent data-testid="log-upload-confirm">
          <AlertDialogHeader>
            <AlertDialogTitle>{t("log.upload.confirmTitle")}</AlertDialogTitle>
            <AlertDialogDescription>{t("log.upload.confirmBody")}</AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>{t("common.cancel")}</AlertDialogCancel>
            <AlertDialogAction onClick={upload.confirm}>
              {t("log.upload.confirm")}
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
      <Dialog open={upload.url !== null} onOpenChange={(open) => !open && upload.closeUrl()}>
        <DialogContent data-testid="log-upload-done">
          <DialogHeader>
            <DialogTitle>{t("log.upload.doneTitle")}</DialogTitle>
            <DialogDescription>{t("log.upload.doneBody")}</DialogDescription>
          </DialogHeader>
          <p className="rounded-md border bg-muted px-2 py-1 font-mono text-xs break-all">
            <span data-testid="log-upload-url">{upload.url}</span>
          </p>
          <DialogFooter>
            <Button
              variant="outline"
              onClick={() => void copyText(upload.url ?? "", t("log.upload.linkName"))}
            >
              <Copy /> {t("log.upload.copy")}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </>
  );
}
