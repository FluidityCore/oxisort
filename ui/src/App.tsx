import { useState, type Dispatch } from "react";
import { FolderCog, LoaderCircle } from "lucide-react";

import { Workspace } from "@/components/Workspace";
import { DiscardChangesDialog } from "@/components/settings/DiscardChangesDialog";
import { GameFolderDialog } from "@/components/settings/GameFolderDialog";
import { Toolbar } from "@/components/toolbar/Toolbar";
import { Button } from "@/components/ui/button";
import { Toaster } from "@/components/ui/sonner";
import { TooltipProvider } from "@/components/ui/tooltip";
import { DEFAULT_GAME_ID } from "@/config";
import { useCommunityRules } from "@/hooks/useCommunityRules";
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

function ModManager({ gameId }: { gameId: string }) {
  const { state, dispatch, scan, sort, save } = useModList(gameId);
  const unsaved = hasUnsavedChanges(state);
  const { asking, guard, confirm, cancel } = useUnsavedGuard(unsaved);
  const [folderOpen, setFolderOpen] = useState(false);
  const rules = useCommunityRules(gameId, () => guard(() => void scan()));
  const files = useModListFiles(gameId, state.status === "ready" ? state.active : null, dispatch);

  return (
    <div className="flex h-screen flex-col">
      <Toolbar
        scan={state.status === "ready" ? state.scan : null}
        busy={state.status === "loading"}
        unsaved={unsaved}
        onRescan={() => guard(() => void scan())}
        onSort={sort}
        onSave={save}
        onGameFolder={() => setFolderOpen(true)}
        updatingRules={rules.updating}
        onUpdateRules={() => void rules.update()}
        onImport={() => guard(() => void files.importList())}
        onExport={() => void files.exportList()}
      />
      <Body
        gameId={gameId}
        state={state}
        dispatch={dispatch}
        onRescan={scan}
        onGameFolder={() => setFolderOpen(true)}
      />
      <GameFolderDialog
        gameId={gameId}
        open={folderOpen}
        onOpenChange={setFolderOpen}
        onChanged={() => guard(() => void scan())}
      />
      <DiscardChangesDialog open={asking} onConfirm={confirm} onCancel={cancel} />
    </div>
  );
}

type BodyProps = {
  gameId: string;
  state: ModListState;
  dispatch: Dispatch<ModListAction>;
  onRescan: () => void;
  onGameFolder: () => void;
};

function Body({ gameId, state, dispatch, onRescan, onGameFolder }: BodyProps) {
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
  return <Workspace gameId={gameId} state={state} dispatch={dispatch} />;
}

function Centered({ children }: { children: React.ReactNode }) {
  return (
    <div className="flex flex-1 flex-col items-center justify-center gap-3 text-sm text-muted-foreground">
      {children}
    </div>
  );
}
