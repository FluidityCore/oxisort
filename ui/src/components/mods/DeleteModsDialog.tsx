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
import type { useDeleteMods } from "@/hooks/useDeleteMods";
import { modsOf } from "@/lib/modActions";
import type { ModsById } from "@/lib/types";

type DeleteModsDialogProps = {
  deletion: ReturnType<typeof useDeleteMods>;
  mods: ModsById;
};

/** Asks before moving the mods of `deletion.pending` to the recycle bin. */
export function DeleteModsDialog({ deletion, mods }: DeleteModsDialogProps) {
  const listed = modsOf(deletion.pending, mods);
  return (
    <AlertDialog open={listed.length > 0} onOpenChange={(open) => !open && deletion.cancel()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>
            Delete {listed.length === 1 ? "this mod" : `${listed.length} mods`}?
          </AlertDialogTitle>
          <AlertDialogDescription>
            Their folders are moved to the recycle bin and the mod list is scanned again.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <ul className="max-h-48 overflow-y-auto text-sm" data-testid="delete-list">
          {listed.map((mod) => (
            <li key={mod.id.id} className="truncate">
              {mod.name}
            </li>
          ))}
        </ul>
        <AlertDialogFooter>
          <AlertDialogCancel>Cancel</AlertDialogCancel>
          <AlertDialogAction variant="destructive" onClick={() => void deletion.confirm()}>
            Delete
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
