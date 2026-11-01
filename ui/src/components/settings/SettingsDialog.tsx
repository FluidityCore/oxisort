import { useState } from "react";
import { useTranslation } from "react-i18next";

import type { GamePaths_Serialize } from "@/bindings";
import { ViewErrorBoundary } from "@/components/ViewErrorBoundary";
import { AppSettingsPages } from "@/components/settings/AppSettingsPages";
import {
  GameSettingsPages,
  type GameSettingsCallbacks,
} from "@/components/settings/GameSettingsPages";
import { SettingsSidebar } from "@/components/settings/SettingsSidebar";
import { GENERAL_TABS, type SettingsPage } from "@/components/settings/settingsPages";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { useInstanceTitle } from "@/hooks/useInstanceTitle";

type SettingsDialogProps = {
  /** The instance the dialog opens on; without one it opens on the app's settings. */
  gameId?: string;
  /** The folders that instance is using now; with nothing saved, those auto-detection found. */
  paths: GamePaths_Serialize | null;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** Called after that instance's game folder changed, so the caller can rescan. */
  onFolderChanged: () => void;
  /** Called after that instance's latest-save comparison was turned on or off. */
  onCompareSaveChanged: (enabled: boolean) => void;
  /** Called after that instance's number of recently-updated days was saved. */
  onRecentDaysChanged: (days: number) => void;
};

const startPage = (gameId?: string): SettingsPage =>
  gameId ? { kind: "game", key: gameId, tab: "paths" } : { kind: "app", tab: "appearance" };

/** App-wide and per-instance settings in one place, picked from a sidebar. */
export function SettingsDialog(props: SettingsDialogProps) {
  return (
    <Dialog open={props.open} onOpenChange={(open) => closeAfterBlur(open, props.onOpenChange)}>
      <DialogContent className="grid h-[min(860px,calc(100vh-4rem))] w-[min(1200px,calc(100vw-4rem))] max-w-none grid-cols-[15rem_minmax(0,1fr)] grid-rows-[minmax(0,1fr)] gap-0 overflow-hidden p-0 sm:max-w-none">
        <ViewErrorBoundary>
          <SettingsBody {...props} />
        </ViewErrorBoundary>
      </DialogContent>
    </Dialog>
  );
}

/**
 * Fields save when they lose focus, and closing unmounts them without a blur, so the focused field
 * is blurred first and its last edit is kept.
 */
function closeAfterBlur(open: boolean, onOpenChange: (open: boolean) => void) {
  if (!open && document.activeElement instanceof HTMLElement) document.activeElement.blur();
  onOpenChange(open);
}

/** Mounted only while the dialog is open, so it always starts on the page of where it opened. */
function SettingsBody(props: SettingsDialogProps) {
  const { gameId } = props;
  const [page, setPage] = useState<SettingsPage>(() => startPage(gameId));
  const [gameKey, setGameKey] = useState<string | null>(gameId ?? null);
  const navigate = (next: SettingsPage) => {
    setPage(next);
    if (next.kind === "game") setGameKey(next.key);
  };
  return (
    <>
      <SettingsSidebar page={page} contextKey={gameId ?? null} onNavigate={navigate} />
      <div className="flex min-h-0 flex-col gap-6 px-8 py-6">
        <PageHeader page={page} />
        <div className="@container min-h-0 flex-1 overflow-y-auto pr-1">
          <AppSettingsPages tab={page.kind === "app" ? page.tab : null} />
          {gameKey && (
            <GameSettingsPages
              key={gameKey}
              gameId={gameKey}
              tab={page.kind === "game" ? page.tab : null}
              {...callbacksFor(gameKey, props)}
            />
          )}
        </div>
      </div>
    </>
  );
}

const ignore = () => {};

/** Only the instance the dialog was opened from has a screen to tell about its changes. */
function callbacksFor(key: string, props: SettingsDialogProps): GameSettingsCallbacks {
  if (key !== props.gameId)
    return {
      paths: null,
      onFolderChanged: ignore,
      onCompareSaveChanged: ignore,
      onRecentDaysChanged: ignore,
    };
  const { paths, onFolderChanged, onCompareSaveChanged, onRecentDaysChanged } = props;
  return { paths, onFolderChanged, onCompareSaveChanged, onRecentDaysChanged };
}

/** The page title, and under it the instance a game page edits; app pages need no scope line. */
function PageHeader({ page }: { page: SettingsPage }) {
  const { t } = useTranslation();
  const instance = useInstanceTitle(page.kind === "game" ? page.key : "", page.kind === "game");
  const scope = page.kind === "game" ? instance : t(`settings.${groupOf(page.tab)}`);
  return (
    <DialogHeader className="gap-1">
      <DialogTitle className="text-xl font-semibold">{t(`settings.tabs.${page.tab}`)}</DialogTitle>
      <DialogDescription className={page.kind === "game" ? "text-sm" : "sr-only"}>
        {scope ?? " "}
      </DialogDescription>
    </DialogHeader>
  );
}

function groupOf(tab: string): "general" | "tools" {
  return GENERAL_TABS.some((general) => general === tab) ? "general" : "tools";
}
