import { FolderOpen, ShieldCheck, Trash2 } from "lucide-react";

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
import type { useTroubleshooting } from "@/hooks/useTroubleshooting";

type TroubleshootingDialogProps = { troubleshooting: ReturnType<typeof useTroubleshooting> };

/** Resets the game's config files, verifies its files through Steam or opens its config folder. */
export function TroubleshootingDialog({ troubleshooting }: TroubleshootingDialogProps) {
  const { open, setOpen, resets, canVerifyFiles, request } = troubleshooting;
  return (
    <>
      <Dialog open={open} onOpenChange={setOpen}>
        <DialogContent className="sm:max-w-xl">
          <DialogHeader>
            <DialogTitle>Troubleshooting</DialogTitle>
            <DialogDescription>
              Fixes for a game that crashes or misbehaves. Reset files go to the trash, so they can
              be restored.
            </DialogDescription>
          </DialogHeader>
          <ul className="flex flex-col gap-3">
            {resets?.map((reset) => (
              <ResetOption key={reset.id} reset={reset} onRequest={request} />
            ))}
          </ul>
          {resets?.length === 0 && (
            <p className="text-sm text-muted-foreground">No config files to reset.</p>
          )}
          <div className="flex flex-wrap gap-2">
            {canVerifyFiles && (
              <Button variant="outline" onClick={troubleshooting.verifyFiles}>
                <ShieldCheck /> Verify game files through Steam
              </Button>
            )}
            <Button variant="outline" onClick={troubleshooting.openConfigFolder}>
              <FolderOpen /> Open config folder
            </Button>
          </div>
        </DialogContent>
      </Dialog>
      <ConfirmResetDialog troubleshooting={troubleshooting} />
    </>
  );
}

type ResetOptionProps = { reset: ConfigResetInfo; onRequest: (reset: ConfigResetInfo) => void };

function ResetOption({ reset, onRequest }: ResetOptionProps) {
  return (
    <li className="flex items-start gap-3 text-sm">
      <div className="min-w-0 flex-1">
        <p className="font-medium">{reset.label}</p>
        <p className="text-xs text-muted-foreground">{reset.description}</p>
      </div>
      <Button variant="outline" size="sm" onClick={() => onRequest(reset)}>
        <Trash2 /> Reset {reset.label.toLowerCase()}
      </Button>
    </li>
  );
}

function ConfirmResetDialog({ troubleshooting }: TroubleshootingDialogProps) {
  const { pending, confirm, cancel } = troubleshooting;
  return (
    <AlertDialog open={pending !== null} onOpenChange={(next) => !next && cancel()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Reset {pending?.label.toLowerCase()}?</AlertDialogTitle>
          <AlertDialogDescription>
            {pending?.files.length === 1
              ? "This file is moved to the trash:"
              : `These ${pending?.files.length} files are moved to the trash:`}
          </AlertDialogDescription>
        </AlertDialogHeader>
        <ul className="max-h-48 overflow-y-auto text-sm" data-testid="reset-files">
          {pending?.files.map((file) => (
            <li key={file}>{file}</li>
          ))}
        </ul>
        <AlertDialogFooter>
          <AlertDialogCancel onClick={cancel}>Cancel</AlertDialogCancel>
          <AlertDialogAction onClick={confirm}>Move to trash</AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
