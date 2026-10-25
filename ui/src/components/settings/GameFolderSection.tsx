import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { useGameFolder } from "@/hooks/useGameFolder";

type GameFolderSectionProps = {
  gameId: string;
  gameName: string;
  /** The folder saved so far; empty means auto-detect. */
  saved: string;
  /** Called after the setting changed, so the caller can rescan. */
  onSaved: () => void;
};

/** Lets the user point at a game folder Oxisort can't detect (e.g. GOG installs). */
export function GameFolderSection({ gameId, gameName, saved, onSaved }: GameFolderSectionProps) {
  const { folder, edit, error, apply } = useGameFolder(gameId, saved, onSaved);
  return (
    <section aria-labelledby="settings-game-folder" className="flex flex-col gap-2">
      <h3 id="settings-game-folder" className="text-sm font-medium">
        Game folder
      </h3>
      <p className="text-sm text-muted-foreground">
        Leave empty to detect the Steam install automatically. Use this for GOG or other installs.
      </p>
      <Input
        value={folder}
        onChange={(e) => edit(e.target.value)}
        placeholder={`Folder where ${gameName} is installed`}
        aria-label="Game folder"
        aria-invalid={error !== null}
      />
      {error && <p className="text-sm text-destructive">{error}</p>}
      <div className="flex justify-end gap-2">
        <Button variant="outline" onClick={() => void apply(null)}>
          Use auto-detection
        </Button>
        <Button onClick={() => void apply(folder.trim() || null)}>Save folder</Button>
      </div>
    </section>
  );
}
