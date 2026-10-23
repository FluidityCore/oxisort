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
import type { useLaunch } from "@/hooks/useLaunch";

type LaunchDialogProps = { launch: ReturnType<typeof useLaunch> };

/** Asked before launching with unsaved changes: the game reads the saved list. */
export function LaunchDialog({ launch }: LaunchDialogProps) {
  return (
    <AlertDialog open={launch.asking} onOpenChange={(next) => !next && launch.cancel()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Save before launching?</AlertDialogTitle>
          <AlertDialogDescription>
            The game loads the saved mod list, not the unsaved changes shown here.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel onClick={launch.cancel}>Cancel</AlertDialogCancel>
          <Button variant="outline" onClick={launch.launchWithoutSaving}>
            Launch without saving
          </Button>
          <AlertDialogAction onClick={launch.saveAndLaunch}>Save and launch</AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
