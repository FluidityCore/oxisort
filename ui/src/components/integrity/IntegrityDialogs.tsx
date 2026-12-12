import { commands, type GameTerms } from "@/bindings";
import { DeleteFoldersDialog } from "@/components/integrity/DeleteFoldersDialog";
import { DuplicateModsDialog } from "@/components/integrity/DuplicateModsDialog";
import { UnreadableModsDialog } from "@/components/integrity/UnreadableModsDialog";
import { useDeleteMods } from "@/hooks/useDeleteMods";
import type { Integrity } from "@/hooks/useIntegrity";
import type { GamePaths } from "@/lib/types";

type IntegrityDialogsProps = {
  gameId: string;
  /** How the game names a mod's manifest and id. */
  terms: GameTerms;
  integrity: Integrity;
  roots: GamePaths["mod_roots"];
  /** Scans the game again after folders were deleted. */
  onDeleted: () => void;
};

/** The duplicate and unreadable mods panels, deleting through one confirmation. */
export function IntegrityDialogs(props: IntegrityDialogsProps) {
  const { gameId, terms, integrity, roots, onDeleted } = props;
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
        terms={terms}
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
