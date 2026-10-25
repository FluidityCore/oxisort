import { useCallback, useState, type Dispatch } from "react";
import { FolderCog, LoaderCircle } from "lucide-react";

import { Workspace } from "@/components/Workspace";
import { HistoryDialog } from "@/components/history/HistoryDialog";
import { DiscardChangesDialog } from "@/components/settings/DiscardChangesDialog";
import { GameFolderDialog } from "@/components/settings/GameFolderDialog";
import { LaunchDialog } from "@/components/settings/LaunchDialog";
import { Toolbar } from "@/components/toolbar/Toolbar";
import { Button } from "@/components/ui/button";
import { Toaster } from "@/components/ui/sonner";
import { TooltipProvider } from "@/components/ui/tooltip";
import { DEFAULT_GAME_ID } from "@/config";
import { useCommunityRules } from "@/hooks/useCommunityRules";
import { useHistoryDialog } from "@/hooks/useHistoryDialog";
import { useLaunch } from "@/hooks/useLaunch";
import { useModList } from "@/hooks/useModList";
import { useModListFiles } from "@/hooks/useModListFiles";
import { useSystemTheme } from "@/hooks/useSystemTheme";
import { useUnsavedGuard } from "@/hooks/useUnsavedGuard";
import { hasUnsavedChanges, type ModListAction, type ModListState } from "@/state/modListReducer";

export function App() {
  useSystemTheme();
  return (
    <TooltipProvider>
      <ModManager gameId={DEFAULT_GAME_ID} />
      <Toaster />
    </TooltipProvider>
  );
}

/** Every hook the mod manager screen needs, wired together. */
function useModManager(gameId: string, onShowMissing: () => void) {
  const list = useModList(gameId, onShowMissing);
  const unsaved = hasUnsavedChanges(list.state);
  const unsavedGuard = useUnsavedGuard(unsaved);
  const rescan = () => unsavedGuard.guard(() => void list.scan());
  const rules = useCommunityRules(gameId, rescan);
  const launch = useLaunch(gameId, unsaved, list.save);
  const active = list.state.status === "ready" ? list.state.active : null;
  const files = useModListFiles(gameId, active, list.dispatch, onShowMissing);
  const history = useHistoryDialog(list.state, list.dispatch, unsavedGuard.guard);
  return { ...list, ...unsavedGuard, unsaved, rescan, rules, launch, files, history };
}

function ModManager({ gameId }: { gameId: string }) {
  const [folderOpen, setFolderOpen] = useState(false);
  const [missingOpen, setMissingOpen] = useState(false);
  const showMissing = useCallback(() => setMissingOpen(true), []);
  const {
    state,
    dispatch,
    scan,
    sort,
    save,
    unsaved,
    rescan,
    rules,
    launch,
    files,
    history,
    ...discard
  } = useModManager(gameId, showMissing);

  return (
    <div className="flex h-screen flex-col">
      <Toolbar
        gameId={gameId}
        scan={state.status === "ready" ? state.scan : null}
        busy={state.status === "loading"}
        unsaved={unsaved}
        onRescan={rescan}
        onSort={sort}
        onSave={() => void save()}
        onGameFolder={() => setFolderOpen(true)}
        updatingRules={rules.updating}
        onUpdateRules={() => void rules.update()}
        onImport={() => discard.guard(() => void files.importList())}
        onExport={() => void files.exportList()}
        onHistory={() => history.setOpen(true)}
        launching={launch.launching}
        onLaunch={launch.request}
      />
      <Body
        gameId={gameId}
        state={state}
        dispatch={dispatch}
        onRescan={scan}
        onGameFolder={() => setFolderOpen(true)}
        missingOpen={missingOpen}
        onMissingOpenChange={setMissingOpen}
        onSort={() => void sort()}
      />
      <GameFolderDialog
        gameId={gameId}
        open={folderOpen}
        onOpenChange={setFolderOpen}
        onChanged={rescan}
      />
      <HistoryDialog
        gameId={gameId}
        open={history.open}
        onOpenChange={history.setOpen}
        current={history.current}
        onRestore={history.restore}
      />
      <DiscardChangesDialog discard={discard} />
      <LaunchDialog launch={launch} />
    </div>
  );
}

type BodyProps = {
  gameId: string;
  state: ModListState;
  dispatch: Dispatch<ModListAction>;
  onRescan: () => void;
  onGameFolder: () => void;
  missingOpen: boolean;
  onMissingOpenChange: (open: boolean) => void;
  onSort: () => void;
};

function Body({ gameId, state, dispatch, onRescan, onGameFolder, ...missing }: BodyProps) {
  if (state.status === "loading") {
    return (
      <Centered>
        <LoaderCircle className="animate-spin" /> Scanning mods…
      </Centered>
    );
  }
  if (state.status === "error") {
    return (
      <Centered>
        <p>{state.message}</p>
        <div className="flex gap-2">
          <Button variant="outline" onClick={onGameFolder}>
            <FolderCog /> Set game folder
          </Button>
          <Button onClick={onRescan}>Try again</Button>
        </div>
      </Centered>
    );
  }
  return <Workspace gameId={gameId} state={state} dispatch={dispatch} {...missing} />;
}

function Centered({ children }: { children: React.ReactNode }) {
  return (
    <div className="flex flex-1 flex-col items-center justify-center gap-3 text-sm text-muted-foreground">
      {children}
    </div>
  );
}
