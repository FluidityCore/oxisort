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
import type { useUnsavedGuard } from "@/hooks/useUnsavedGuard";

type DiscardChangesDialogProps = {
  discard: Pick<ReturnType<typeof useUnsavedGuard>, "asking" | "confirm" | "cancel">;
};

export function DiscardChangesDialog({ discard }: DiscardChangesDialogProps) {
  return (
    <AlertDialog open={discard.asking} onOpenChange={(next) => !next && discard.cancel()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Discard unsaved changes?</AlertDialogTitle>
          <AlertDialogDescription>
            Your active mod list has changes that weren't saved to the game.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel onClick={discard.cancel}>Keep editing</AlertDialogCancel>
          <AlertDialogAction variant="destructive" onClick={discard.confirm}>
            Discard changes
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
