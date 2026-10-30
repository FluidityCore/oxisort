import { useTranslation } from "react-i18next";

import { DetectedPath } from "@/components/settings/DetectedPath";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { useGameFolder } from "@/hooks/useGameFolder";

type GameFolderSectionProps = {
  gameId: string;
  gameName: string;
  /** The folder saved so far; empty means auto-detect. */
  saved: string;
  /** The folder auto-detection finds, shown while nothing is saved. */
  detected: string | null;
  /** Called after the setting changed, so the caller can rescan. */
  onSaved: () => void;
};

/** Lets the user point at a game folder Oxisort can't detect (e.g. GOG installs). */
export function GameFolderSection({
  gameId,
  gameName,
  saved,
  detected,
  onSaved,
}: GameFolderSectionProps) {
  const { t } = useTranslation();
  const { folder, edit, error, apply } = useGameFolder(gameId, saved, onSaved);
  return (
    <section aria-labelledby="settings-game-folder" className="flex flex-col gap-2">
      <h3 id="settings-game-folder" className="text-sm font-medium">
        {t("settings.gameFolder.title")}
      </h3>
      <p className="text-sm text-muted-foreground">{t("settings.gameFolder.description")}</p>
      {saved === "" && <DetectedPath path={detected} />}
      <Input
        value={folder}
        onChange={(e) => edit(e.target.value)}
        placeholder={t("settings.gameFolder.placeholder", { game: gameName })}
        aria-label={t("settings.gameFolder.title")}
        aria-invalid={error !== null}
      />
      {error && <p className="text-sm text-destructive">{error}</p>}
      <div className="flex flex-wrap justify-end gap-2">
        <Button variant="outline" onClick={() => void apply(null)}>
          {t("settings.gameFolder.auto")}
        </Button>
        <Button onClick={() => void apply(folder.trim() || null)}>
          {t("settings.gameFolder.save")}
        </Button>
      </div>
    </section>
  );
}
