import type { GameInfo, GamePaths_Serialize, GameSettings_Serialize } from "@/bindings";
import { ConfigFolderSection } from "@/components/settings/ConfigFolderSection";
import { DownloadsSection } from "@/components/settings/DownloadsSection";
import { DatabasesSection } from "@/components/settings/DatabasesSection";
import { GameFolderSection } from "@/components/settings/GameFolderSection";
import { IntegritySection } from "@/components/settings/IntegritySection";
import { LastSaveSection } from "@/components/settings/LastSaveSection";
import { LaunchSection } from "@/components/settings/LaunchSection";
import { LoadTimesSection } from "@/components/settings/LoadTimesSection";
import { RecentUpdatesSection } from "@/components/settings/RecentUpdatesSection";
import { SavesBackupSection } from "@/components/settings/SavesBackupSection";
import { SettingsPanel } from "@/components/settings/SettingsPanel";
import { SortSection } from "@/components/settings/SortSection";
import type { GameTab } from "@/components/settings/settingsPages";
import { useGameSettings } from "@/hooks/useGameSettings";

/** What the screen that opened the dialog needs to hear about its own instance. */
export type GameSettingsCallbacks = {
  /** The folders the open instance uses now; null for any other instance. */
  paths: GamePaths_Serialize | null;
  onFolderChanged: () => void;
  onCompareSaveChanged: (enabled: boolean) => void;
  onRecentDaysChanged: (days: number) => void;
};

type GameSettingsPagesProps = GameSettingsCallbacks & {
  /** The instance whose settings these are. */
  gameId: string;
  tab: GameTab | null;
};

/** One instance's settings. Every page stays mounted so unsaved edits survive switching. */
export function GameSettingsPages({ tab, ...props }: GameSettingsPagesProps) {
  const loaded = useGameSettings(props.gameId);
  if (loaded.status === "error")
    return tab && <p className="text-sm text-destructive">{loaded.message}</p>;
  if (loaded.status === "loading") return null;
  const saved = { ...props, settings: loaded.settings, game: loaded.game };
  return (
    <>
      <SettingsPanel active={tab === "paths"}>
        <PathsPage {...saved} />
      </SettingsPanel>
      <SettingsPanel active={tab === "game"}>
        <GamePage {...saved} />
      </SettingsPanel>
      <SettingsPanel active={tab === "sorting"}>
        <SortingPage {...saved} />
      </SettingsPanel>
      <SettingsPanel active={tab === "databases"}>
        <DatabasesSection
          gameId={saved.gameId}
          saved={saved.settings}
          offered={saved.game.databases}
        />
      </SettingsPanel>
    </>
  );
}

type PageProps = Omit<GameSettingsPagesProps, "tab"> & {
  settings: GameSettings_Serialize;
  game: GameInfo;
};

/** Saving a folder keeps the dialog open; the list rescans behind it. */
function PathsPage({ gameId, settings, game, paths, onFolderChanged: onSaved }: PageProps) {
  return (
    <>
      <GameFolderSection
        gameId={gameId}
        gameName={game.name}
        saved={settings.game_dir ?? ""}
        detected={paths?.game_dir ?? null}
        onSaved={onSaved}
      />
      <ConfigFolderSection
        gameId={gameId}
        saved={settings.config_dir ?? ""}
        detected={paths?.config_dir ?? null}
        managed={!!settings.private_data_dir}
        onSaved={onSaved}
      />
    </>
  );
}

function GamePage({ gameId, settings, game, onCompareSaveChanged }: PageProps) {
  return (
    <>
      <LaunchSection gameId={gameId} game={game} saved={settings} />
      <LastSaveSection gameId={gameId} saved={settings} onChanged={onCompareSaveChanged} />
      <LoadTimesSection gameId={gameId} saved={settings} />
      <SavesBackupSection gameId={gameId} saved={settings} />
      {game.mod_portal && <DownloadsSection gameId={gameId} saved={settings} />}
    </>
  );
}

function SortingPage({ gameId, settings, onRecentDaysChanged }: PageProps) {
  return (
    <>
      <SortSection gameId={gameId} saved={settings} />
      <IntegritySection gameId={gameId} saved={settings} />
      <RecentUpdatesSection gameId={gameId} saved={settings} onChanged={onRecentDaysChanged} />
    </>
  );
}
