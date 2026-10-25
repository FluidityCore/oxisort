import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { useGameFolder } from "@/hooks/useGameFolder";

type GameFolderDialogProps = {
  gameId: string;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** Called after the setting changed, so the caller can rescan. */
  onChanged: () => void;
};

/** Lets the user point at a game folder Oxisort can't detect (e.g. GOG installs). */
export function GameFolderDialog({ gameId, open, onOpenChange, onChanged }: GameFolderDialogProps) {
  const { folder, gameName, edit, error, apply } = useGameFolder(gameId, open, () => {
    onOpenChange(false);
    onChanged();
  });

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Game folder</DialogTitle>
          <DialogDescription>
            Leave empty to detect the Steam install automatically. Use this for GOG or other
            installs.
          </DialogDescription>
        </DialogHeader>
        <Input
          value={folder}
          onChange={(e) => edit(e.target.value)}
          placeholder={`Folder where ${gameName ?? "the game"} is installed`}
          aria-label="Game folder"
          aria-invalid={error !== null}
        />
        {error && <p className="text-sm text-destructive">{error}</p>}
        <DialogFooter>
          <Button variant="outline" onClick={() => void apply(null)}>
            Use auto-detection
          </Button>
          <Button onClick={() => void apply(folder.trim() || null)}>Save folder</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
