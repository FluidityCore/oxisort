import { commands } from "@/bindings";
import { DeleteFoldersDialog } from "@/components/integrity/DeleteFoldersDialog";
import { DuplicateModsDialog } from "@/components/integrity/DuplicateModsDialog";
import { UnreadableModsDialog } from "@/components/integrity/UnreadableModsDialog";
import { useDeleteMods } from "@/hooks/useDeleteMods";
import type { Integrity } from "@/hooks/useIntegrity";
import type { GamePaths } from "@/lib/types";

type IntegrityDialogsProps = {
  gameId: string;
  integrity: Integrity;
  roots: GamePaths["mod_roots"];
  /** Scans the game again after folders were deleted. */
  onDeleted: () => void;
};

/** The duplicate and unreadable mods panels, deleting through one confirmation. */
export function IntegrityDialogs({ gameId, integrity, roots, onDeleted }: IntegrityDialogsProps) {
  const { open, setOpen } = integrity;
  const deletion = useDeleteMods(gameId, onDeleted, commands.deleteModFolders);
  return (
    <>
      <DuplicateModsDialog
        gameId={gameId}
        open={open === "duplicates"}
        onOpenChange={(next) => setOpen(next ? "duplicates" : null)}
        groups={integrity.duplicates}
        onDelete={deletion.request}
      />
      <UnreadableModsDialog
        open={open === "unreadable"}
        onOpenChange={(next) => setOpen(next ? "unreadable" : null)}
        issues={integrity.unreadable}
        roots={roots}
        ignoredCount={integrity.ignored.length}
        onIgnore={(paths) => void integrity.ignore(paths)}
        onShowIgnored={() => void integrity.showIgnored()}
        onDelete={deletion.request}
      />
      <DeleteFoldersDialog deletion={deletion} />
    </>
  );
}
