import { Settings } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { GameEntry } from "@/bindings";
import { Breadcrumbs } from "@/components/library/Breadcrumbs";
import { SettingsDialog } from "@/components/settings/SettingsDialog";
import { Button } from "@/components/ui/button";
import { useShortcuts } from "@/hooks/useShortcuts";

type HeaderProps = {
  game?: GameEntry;
  /** The instance the settings open on; without one they open on the app's settings. */
  settingsGame?: string;
  onGames: () => void;
  onChanged: () => void;
};

export function LibraryHeader({ game, settingsGame, onGames, onChanged }: HeaderProps) {
  const { t } = useTranslation();
  const [settingsOpen, setSettingsOpen] = useState(false);
  useShortcuts({ settings: () => setSettingsOpen(true) });
  return (
    <header className="flex items-center justify-between border-b px-3 py-2">
      <Breadcrumbs game={game} onGames={onGames} />
      <Button variant="ghost" size="sm" onClick={() => setSettingsOpen(true)}>
        <Settings />
        {t("settings.title")}
      </Button>
      <LibrarySettings
        gameId={settingsGame}
        open={settingsOpen}
        onOpenChange={setSettingsOpen}
        onChanged={onChanged}
      />
    </header>
  );
}

type LibrarySettingsProps = {
  /** The instance to open on; without one the dialog opens on the app's settings. */
  gameId?: string;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onChanged: () => void;
};
const unchanged = () => {};

export function LibrarySettings({ gameId, open, onOpenChange, onChanged }: LibrarySettingsProps) {
  return (
    <SettingsDialog
      gameId={gameId}
      paths={null}
      open={open}
      onOpenChange={onOpenChange}
      onFolderChanged={onChanged}
      onCompareSaveChanged={unchanged}
      onRecentDaysChanged={unchanged}
    />
  );
}
