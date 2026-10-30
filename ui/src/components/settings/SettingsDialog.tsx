import type { ReactNode } from "react";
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
import { StartupSection } from "@/components/settings/StartupSection";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import type { GameInfo, GamePaths_Serialize, GameSettings_Serialize } from "@/bindings";
import { useGameSettings } from "@/hooks/useGameSettings";

type SettingsDialogProps = {
  gameId: string;
  /** The folders the game is using now; with nothing saved, those auto-detection found. */
  paths: GamePaths_Serialize | null;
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
  paths,
  open,
  onOpenChange,
  onFolderChanged,
  onCompareSaveChanged,
  onRecentDaysChanged,
}: SettingsDialogProps) {
  const { t } = useTranslation();
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="h-[80vh] grid-cols-[minmax(0,1fr)] grid-rows-[auto_minmax(0,1fr)] overflow-hidden sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>{t("settings.title")}</DialogTitle>
          <DialogDescription>{t("settings.description")}</DialogDescription>
        </DialogHeader>
        <SettingsSections
          gameId={gameId}
          paths={paths}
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
  paths: GamePaths_Serialize | null;
  onClose: () => void;
  onFolderChanged: () => void;
  onCompareSaveChanged: (enabled: boolean) => void;
  onRecentDaysChanged: (days: number) => void;
};

/** Mounted only while the dialog is open, so the sections always start from the saved values. */
function SettingsSections(props: SectionsProps) {
  const { t } = useTranslation();
  const loaded = useGameSettings(props.gameId);
  if (loaded.status === "error")
    return <p className="text-sm text-destructive">{loaded.message}</p>;
  if (loaded.status === "loading") return null;
  const { settings, game } = loaded;
  const saved = { ...props, settings, game };
  return (
    <Tabs defaultValue="paths" className="min-h-0 min-w-0">
      <TabsList className="w-full">
        {TABS.map((tab) => (
          <TabsTrigger key={tab} value={tab}>
            {t(`settings.tabs.${tab}`)}
          </TabsTrigger>
        ))}
      </TabsList>
      <TabPanel value="paths">
        <PathsTab {...saved} />
      </TabPanel>
      <TabPanel value="game">
        <GameTab {...saved} />
      </TabPanel>
      <TabPanel value="sorting">
        <SortingTab {...saved} />
      </TabPanel>
      <TabPanel value="tools">
        <ToolsTab game={game} />
      </TabPanel>
      <TabPanel value="app">
        <AppTab />
      </TabPanel>
    </Tabs>
  );
}

const TABS = ["paths", "game", "sorting", "tools", "app"] as const;

/** Every panel stays mounted, so edits in a tab you switched away from aren't lost. */
function TabPanel({ value, children }: { value: (typeof TABS)[number]; children: ReactNode }) {
  return (
    <TabsContent
      value={value}
      forceMount
      className="flex min-h-0 flex-col gap-6 overflow-y-auto pr-1 data-[state=inactive]:hidden"
    >
      {children}
    </TabsContent>
  );
}

type TabProps = SectionsProps & { settings: GameSettings_Serialize; game: GameInfo };

function PathsTab({ gameId, settings, game, paths, onClose, onFolderChanged }: TabProps) {
  const onSaved = () => {
    onClose();
    onFolderChanged();
  };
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
        onSaved={onSaved}
      />
      <WatchFoldersSection />
    </>
  );
}

function GameTab({ gameId, settings, game, onClose, onCompareSaveChanged }: TabProps) {
  return (
    <>
      <LaunchSection game={game} saved={settings} onSaved={onClose} />
      <LastSaveSection gameId={gameId} saved={settings} onChanged={onCompareSaveChanged} />
      <LoadTimesSection gameId={gameId} saved={settings} />
      <SavesBackupSection gameId={gameId} saved={settings} />
    </>
  );
}

function SortingTab({ gameId, settings, onRecentDaysChanged }: TabProps) {
  return (
    <>
      <SortSection gameId={gameId} saved={settings} />
      <IntegritySection gameId={gameId} saved={settings} />
      <RecentUpdatesSection gameId={gameId} saved={settings} onChanged={onRecentDaysChanged} />
      <DatabasesSection gameId={gameId} saved={settings} />
    </>
  );
}

function ToolsTab({ game }: { game: GameInfo }) {
  return (
    <>
      {game.steam && <SteamCmdSection />}
      {game.textures && <ToddsSection />}
      <EditorSection />
    </>
  );
}

function AppTab() {
  return (
    <>
      <AppearanceSection />
      <LanguageSection />
      <StartupSection />
      <AppUpdatesSection />
    </>
  );
}
