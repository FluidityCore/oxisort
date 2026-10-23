import { LoaderCircle } from "lucide-react";

import { Workspace } from "@/components/Workspace";
import { Toolbar } from "@/components/toolbar/Toolbar";
import { Button } from "@/components/ui/button";
import { Toaster } from "@/components/ui/sonner";
import { TooltipProvider } from "@/components/ui/tooltip";
import { DEFAULT_GAME_ID } from "@/config";
import { useModList } from "@/hooks/useModList";
import { useSystemTheme } from "@/hooks/useSystemTheme";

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
  return (
    <div className="flex h-screen flex-col">
      <Toolbar
        scan={state.status === "ready" ? state.scan : null}
        busy={state.status === "loading"}
        onRescan={scan}
        onSort={sort}
        onSave={save}
      />
      {state.status === "loading" && (
        <Centered>
          <LoaderCircle className="animate-spin" /> Scanning mods…
        </Centered>
      )}
      {state.status === "error" && (
        <Centered>
          <p>{state.message}</p>
          <Button onClick={scan}>Try again</Button>
        </Centered>
      )}
      {state.status === "ready" && <Workspace gameId={gameId} state={state} dispatch={dispatch} />}
    </div>
  );
}

function Centered({ children }: { children: React.ReactNode }) {
  return (
    <div className="flex flex-1 flex-col items-center justify-center gap-3 text-sm text-muted-foreground">
      {children}
    </div>
  );
}
