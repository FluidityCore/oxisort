import {
  ArrowDownUp,
  ListOrdered,
  Play,
  RefreshCw,
  Save,
  ScrollText,
  Settings,
  Wrench,
} from "lucide-react";

import type { GameEntry } from "@/bindings";
import type { SharedList } from "@/bindings";
import { GameSelect } from "@/components/toolbar/GameSelect";
import { AddModButton } from "@/components/toolbar/AddModButton";
import { ListFileButtons } from "@/components/toolbar/ListFileButtons";
import { FoldersButton } from "@/components/toolbar/FoldersButton";
import { ReplacementsButton } from "@/components/toolbar/ReplacementsButton";
import { RulesButton } from "@/components/toolbar/RulesButton";
import { TexturesButton } from "@/components/toolbar/TexturesButton";
import { UpdatesButton } from "@/components/toolbar/UpdatesButton";
import { WorkshopButton } from "@/components/toolbar/WorkshopButton";
import { Button } from "@/components/ui/button";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import type { Replacements } from "@/hooks/useReplacements";
import type { ToddsRun } from "@/hooks/useToddsRun";
import { NO_ACTIVE_LIST } from "@/lib/messages";
import type { ScanResult } from "@/lib/types";

type ToolbarProps = {
  gameId: string;
  games: GameEntry[];
  onSelectGame: (gameId: string) => void;
  scan: ScanResult | null;
  busy: boolean;
  unsaved: boolean;
  onRescan: () => void;
  onModInstalled: () => void;
  onSort: () => void;
  onSave: () => void;
  onSettings: () => void;
  updatingRules: boolean;
  onUpdateRules: () => void;
  onEditRules: () => void;
  onImport: () => void;
  onAppend: () => void;
  onExport: () => void;
  onCopy: () => void;
  onHistory: () => void;
  onImportLink: (link: string) => Promise<boolean>;
  onShareRentry: () => Promise<SharedList | null>;
  checkingUpdates: boolean;
  onCheckUpdates: () => void;
  launching: boolean;
  onLaunch: () => void;
  logOpen: boolean;
  onToggleLog: () => void;
  onTroubleshooting: () => void;
  replacements: Replacements;
  textures: ToddsRun;
};

export function Toolbar(props: ToolbarProps) {
  const { scan, busy } = props;
  return (
    <header className="flex items-center gap-3 border-b px-3 py-2">
      <h1 className="font-semibold">Oxisort</h1>
      <GameSelect games={props.games} gameId={props.gameId} onSelect={props.onSelectGame} />
      {scan && <GameSummary scan={scan} />}
      <div className="ml-auto flex gap-2">
        <ToolbarMenus {...props} />
        <Button variant="outline" size="sm" onClick={props.onRescan} disabled={busy}>
          <RefreshCw /> Rescan
        </Button>
        <Button size="sm" onClick={props.onSort} disabled={busy || !scan}>
          <ArrowDownUp /> Sort
        </Button>
        <SaveButton
          canSave={!busy && Boolean(scan?.active)}
          unsaved={props.unsaved}
          onSave={props.onSave}
        />
        <Button size="sm" onClick={props.onLaunch} disabled={busy || !scan || props.launching}>
          <Play /> Play
        </Button>
      </div>
    </header>
  );
}

function ToolbarMenus(props: ToolbarProps) {
  return (
    <>
      <FoldersButton gameId={props.gameId} />
      <AddModButton
        gameId={props.gameId}
        disabled={props.busy || !props.scan}
        onInstalled={props.onModInstalled}
      />
      <WorkshopButton gameId={props.gameId} onRescan={props.onRescan} />
      <Button variant="ghost" size="sm" onClick={props.onSettings} aria-label="Settings">
        <Settings />
      </Button>
      <RulesButton
        community={props.scan?.community_rules ?? null}
        updating={props.updatingRules}
        disabled={props.busy}
        onUpdate={props.onUpdateRules}
      />
      <Button
        variant="outline"
        size="sm"
        onClick={props.onEditRules}
        disabled={props.busy || !props.scan}
      >
        <ListOrdered /> My rules
      </Button>
      <UpdatesButton
        checking={props.checkingUpdates}
        disabled={props.busy || !props.scan}
        onCheck={props.onCheckUpdates}
      />
      <ReplacementsButton replacements={props.replacements} disabled={props.busy || !props.scan} />
      <TexturesButton run={props.textures} disabled={props.busy || !props.scan} />
      <Button
        variant={props.logOpen ? "default" : "outline"}
        size="sm"
        aria-pressed={props.logOpen}
        onClick={props.onToggleLog}
        disabled={props.busy || !props.scan}
      >
        <ScrollText /> Log
      </Button>
      <Button
        variant="outline"
        size="sm"
        onClick={props.onTroubleshooting}
        disabled={props.busy || !props.scan}
      >
        <Wrench /> Troubleshooting
      </Button>
      <ListFileButtons
        disabled={props.busy || !props.scan}
        onImport={props.onImport}
        onAppend={props.onAppend}
        onExport={props.onExport}
        onCopy={props.onCopy}
        onHistory={props.onHistory}
        onImportLink={props.onImportLink}
        onShareRentry={props.onShareRentry}
      />
    </>
  );
}

/** Game version and folder of the scanned install. */
function GameSummary({ scan }: { scan: ScanResult }) {
  return (
    <p className="min-w-0 truncate text-xs text-muted-foreground">
      {scan.game_version ? `v${scan.game_version} · ` : ""}
      {scan.paths.game_dir}
    </p>
  );
}

type SaveButtonProps = { canSave: boolean; unsaved: boolean; onSave: () => void };

/** Saving is only allowed once the game has written its own active list. */
function SaveButton({ canSave, unsaved, onSave }: SaveButtonProps) {
  if (canSave) {
    return (
      <Button variant={unsaved ? "default" : "outline"} size="sm" onClick={onSave}>
        <Save /> Save
        {unsaved && (
          <span className="size-1.5 rounded-full bg-warning" aria-label="Unsaved changes" />
        )}
      </Button>
    );
  }
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        {/* Disabled buttons don't fire pointer events, so the span hosts the tooltip. */}
        <span tabIndex={0}>
          <Button variant="outline" size="sm" disabled>
            <Save /> Save
          </Button>
        </span>
      </TooltipTrigger>
      <TooltipContent>{NO_ACTIVE_LIST}</TooltipContent>
    </Tooltip>
  );
}
