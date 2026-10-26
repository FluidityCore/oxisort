import { ConfirmModsDialog } from "@/components/mods/ConfirmModsDialog";
import type { ToddsRun } from "@/hooks/useToddsRun";
import type { ModsById } from "@/lib/types";

/** Asks before deleting the optimized textures of the mods in `run.cleaning.pending`. */
export function CleanTexturesDialog({ run, mods }: { run: ToddsRun; mods: ModsById }) {
  return (
    <ConfirmModsDialog
      action={run.cleaning}
      mods={mods}
      title={(count) =>
        `Delete optimized textures of ${count === 1 ? "this mod" : `${count} mods`}?`
      }
      description="This deletes the .dds textures todds made. You can optimize again later."
      confirmLabel="Delete textures"
      listTestId="clean-textures-list"
    />
  );
}
