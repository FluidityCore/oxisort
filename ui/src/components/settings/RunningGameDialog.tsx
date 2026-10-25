import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import type { useLaunch } from "@/hooks/useLaunch";

type RunningGameDialogProps = { launch: ReturnType<typeof useLaunch> };

export function RunningGameDialog({ launch }: RunningGameDialogProps) {
  return (
    <AlertDialog
      open={launch.runningGame !== null}
      onOpenChange={(open) => !open && launch.cancelRunning()}
    >
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{launch.runningGame} is already running</AlertDialogTitle>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel onClick={launch.cancelRunning}>Cancel</AlertDialogCancel>
          <AlertDialogAction onClick={launch.launchAnyway}>Launch anyway</AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
