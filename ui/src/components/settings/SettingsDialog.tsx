import { useTranslation } from "react-i18next";

import { ConfigFolderSection } from "@/components/settings/ConfigFolderSection";
import { DatabasesSection } from "@/components/settings/DatabasesSection";
import { EditorSection } from "@/components/settings/EditorSection";
import { AppUpdatesSection } from "@/components/settings/AppUpdatesSection";
import { GameFolderSection } from "@/components/settings/GameFolderSection";
import { AppearanceSection } from "@/components/settings/AppearanceSection";
import { LanguageSection } from "@/components/settings/LanguageSection";
import { LastSaveSection } from "@/components/settings/LastSaveSection";
import { LoadTimesSection } from "@/components/settings/LoadTimesSection";
import { SavesBackupSection } from "@/components/settings/SavesBackupSection";
import { RecentUpdatesSection } from "@/components/settings/RecentUpdatesSection";
import { LaunchSection } from "@/components/settings/LaunchSection";
import { IntegritySection } from "@/components/settings/IntegritySection";
import { SortSection } from "@/components/settings/SortSection";
import { SteamCmdSection } from "@/components/settings/SteamCmdSection";
import { ToddsSection } from "@/components/settings/ToddsSection";
import { WatchFoldersSection } from "@/components/settings/WatchFoldersSection";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { useGameSettings } from "@/hooks/useGameSettings";

type SettingsDialogProps = {
  gameId: string;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** Called after the game folder changed, so the caller can rescan. */
  onFolderChanged: () => void;
  /** Called after the latest-save comparison was turned on or off. */
  onCompareSaveChanged: (enabled: boolean) => void;
  /** Called after the number of days a mod counts as recently updated was saved. */
  onRecentDaysChanged: (days: number) => void;
};

/** The current game's settings. Each section saves with its own button and closes the dialog. */
export function SettingsDialog({
  gameId,
  open,
  onOpenChange,
  onFolderChanged,
  onCompareSaveChanged,
  onRecentDaysChanged,
}: SettingsDialogProps) {
  const { t } = useTranslation();
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="max-h-[90vh] grid-cols-[minmax(0,1fr)] overflow-x-hidden overflow-y-auto sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>{t("settings.title")}</DialogTitle>
          <DialogDescription>{t("settings.description")}</DialogDescription>
        </DialogHeader>
        <SettingsSections
          gameId={gameId}
          onClose={() => onOpenChange(false)}
          onFolderChanged={onFolderChanged}
          onCompareSaveChanged={onCompareSaveChanged}
          onRecentDaysChanged={onRecentDaysChanged}
        />
      </DialogContent>
    </Dialog>
  );
}

type SectionsProps = {
  gameId: string;
  onClose: () => void;
  onFolderChanged: () => void;
  onCompareSaveChanged: (enabled: boolean) => void;
  onRecentDaysChanged: (days: number) => void;
};

/** Mounted only while the dialog is open, so the sections always start from the saved values. */
function SettingsSections({
  gameId,
  onClose,
  onFolderChanged,
  onCompareSaveChanged,
  onRecentDaysChanged,
}: SectionsProps) {
  const loaded = useGameSettings(gameId);
  if (loaded.status === "error")
    return <p className="text-sm text-destructive">{loaded.message}</p>;
  if (loaded.status === "loading") return null;
  const { settings, game } = loaded;
  return (
    <div className="flex min-w-0 flex-col gap-6">
      <GameFolderSection
        gameId={gameId}
        gameName={game.name}
        saved={settings.game_dir ?? ""}
        onSaved={() => {
          onClose();
          onFolderChanged();
        }}
      />
      <ConfigFolderSection
        gameId={gameId}
        saved={settings.config_dir ?? ""}
        onSaved={() => {
          onClose();
          onFolderChanged();
        }}
      />
      <LaunchSection game={game} saved={settings} onSaved={onClose} />
      <SortSection gameId={gameId} saved={settings} />
      <IntegritySection gameId={gameId} saved={settings} />
      <LastSaveSection gameId={gameId} saved={settings} onChanged={onCompareSaveChanged} />
      <LoadTimesSection gameId={gameId} saved={settings} />
      <RecentUpdatesSection gameId={gameId} saved={settings} onChanged={onRecentDaysChanged} />
      <SavesBackupSection gameId={gameId} saved={settings} />
      {game.steam && <SteamCmdSection />}
      {game.textures && <ToddsSection />}
      <DatabasesSection gameId={gameId} saved={settings} />
      <WatchFoldersSection />
      <AppearanceSection />
      <EditorSection />
      <LanguageSection />
      <AppUpdatesSection />
    </div>
  );
}
