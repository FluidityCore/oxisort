import { ArrowDownUp, Play, RefreshCw, Save } from "lucide-react";
import { useTranslation } from "react-i18next";

import type { GameEntry } from "@/bindings";
import type { SharedList } from "@/bindings";
import { FileMenu } from "@/components/toolbar/FileMenu";
import { InstanceSelect } from "@/components/instances/InstanceSelect";
import { GameSelect } from "@/components/toolbar/GameSelect";
import { HelpMenu } from "@/components/toolbar/HelpMenu";
import { ModsMenu } from "@/components/toolbar/ModsMenu";
import { RulesMenu } from "@/components/toolbar/RulesMenu";
import { ToolsMenu } from "@/components/toolbar/ToolsMenu";
import { WorkshopMenu } from "@/components/toolbar/WorkshopMenu";
import { Button } from "@/components/ui/button";
import { Menubar } from "@/components/ui/menubar";
import { Separator } from "@/components/ui/separator";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import type { GithubMods } from "@/hooks/useGithubMods";
import type { Replacements } from "@/hooks/useReplacements";
import type { ToddsRun } from "@/hooks/useToddsRun";
import { SHORTCUTS } from "@/lib/shortcuts";
import type { ScanResult } from "@/lib/types";
import type { IntegrityPanel } from "@/hooks/useIntegrity";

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
  onImportSave: () => void;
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
  onFileSearch: () => void;
  onActivateDependencies: () => void;
  integrity: { duplicates: number; unreadable: number; onOpen: (panel: IntegrityPanel) => void };
  onClear: (removeExpansions: boolean) => void;
  onRestore: () => void;
  steamCmdSupported: boolean;
  /** The Workshop download list: how many items it holds, and a way to open it. */
  downloadList: { count: number; onOpen: () => void };
  replacements: Replacements;
  github: GithubMods;
  textures: ToddsRun;
};

export function Toolbar(props: ToolbarProps) {
  const { scan } = props;
  return (
    <header className="flex flex-col border-b">
      <div className="flex flex-wrap items-center gap-x-3 gap-y-1 px-3 py-1.5">
        <h1 className="font-semibold">Oxisort</h1>
        <ToolbarMenus {...props} />
        <div className="ml-auto flex flex-wrap items-center gap-2">
          <GameSelect games={props.games} gameId={props.gameId} onSelect={props.onSelectGame} />
          <InstanceSelect gameId={props.gameId} onSelect={props.onSelectGame} />
        </div>
      </div>
      <div className="flex flex-wrap items-center gap-x-4 gap-y-1 border-t bg-muted/40 px-3 py-1">
        {scan && <GameSummary scan={scan} />}
        <DailyActions {...props} />
      </div>
    </header>
  );
}

/** Everything that isn't an everyday action, grouped by what it works on. */
function ToolbarMenus(props: ToolbarProps) {
  const { scan } = props;
  const disabled = props.busy || !scan;
  return (
    <Menubar>
      <FileMenu
        gameId={props.gameId}
        disabled={disabled}
        onImport={props.onImport}
        onImportSave={props.onImportSave}
        onAppend={props.onAppend}
        onExport={props.onExport}
        onCopy={props.onCopy}
        onHistory={props.onHistory}
        onImportLink={props.onImportLink}
        onShareRentry={props.onShareRentry}
        onSettings={props.onSettings}
      />
      <ModsMenu
        gameId={props.gameId}
        disabled={disabled}
        onModInstalled={props.onModInstalled}
        replacements={props.replacements}
        github={props.github}
        checkingUpdates={props.checkingUpdates}
        onCheckUpdates={props.onCheckUpdates}
        onActivateDependencies={props.onActivateDependencies}
        integrity={props.integrity}
        clearRestore={{
          canRestore: props.unsaved,
          onClear: props.onClear,
          onRestore: props.onRestore,
        }}
      />
      <RulesMenu
        community={scan?.community_rules ?? null}
        updating={props.updatingRules}
        busy={props.busy}
        disabled={disabled}
        onEdit={props.onEditRules}
        onUpdate={props.onUpdateRules}
      />
      <WorkshopMenu
        gameId={props.gameId}
        steamCmdSupported={props.steamCmdSupported}
        downloadList={props.downloadList}
        scan={scan}
        onRescan={props.onRescan}
      />
      <ToolsMenu
        disabled={disabled}
        textures={props.textures}
        logOpen={props.logOpen}
        onToggleLog={props.onToggleLog}
        onTroubleshooting={props.onTroubleshooting}
        onFileSearch={props.onFileSearch}
      />
      <HelpMenu />
    </Menubar>
  );
}

function DailyActions(props: ToolbarProps) {
  const { t } = useTranslation();
  const { scan, busy } = props;
  return (
    <div className="ml-auto flex items-center gap-2">
      <Button variant="outline" size="sm" onClick={props.onRescan} disabled={busy}>
        <RefreshCw /> {t("toolbar.rescan")}
      </Button>
      <Separator orientation="vertical" className="h-5 self-center" />
      <Button size="sm" onClick={props.onSort} disabled={busy || !scan}>
        <ArrowDownUp /> {t("toolbar.sort")}
      </Button>
      <SaveButton canSave={!busy && scan !== null} unsaved={props.unsaved} onSave={props.onSave} />
      <Separator orientation="vertical" className="h-5 self-center" />
      <Button size="sm" onClick={props.onLaunch} disabled={busy || !scan || props.launching}>
        <Play /> {t("toolbar.play")}
      </Button>
    </div>
  );
}

/** Game version and folder of the scanned install; the folder shrinks first and shows in full on hover. */
function GameSummary({ scan }: { scan: ScanResult }) {
  const { game_version: version, paths } = scan;
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <p className="flex min-w-0 flex-1 basis-48 items-baseline gap-1.5 text-xs text-muted-foreground">
          {version && <span className="shrink-0 font-medium text-foreground">v{version}</span>}
          <span className="truncate">{paths.game_dir}</span>
        </p>
      </TooltipTrigger>
      <TooltipContent className="max-w-xl break-all">{paths.game_dir}</TooltipContent>
    </Tooltip>
  );
}

type SaveButtonProps = { canSave: boolean; unsaved: boolean; onSave: () => void };

function SaveButton({ canSave, unsaved, onSave }: SaveButtonProps) {
  const { t } = useTranslation();
  if (canSave) {
    return (
      <Tooltip>
        <TooltipTrigger asChild>
          <Button
            variant={unsaved ? "default" : "outline"}
            size="sm"
            aria-keyshortcuts="Control+S"
            onClick={onSave}
          >
            <Save /> {t("common.save")}
            {unsaved && (
              <span
                className="size-1.5 rounded-full bg-warning"
                aria-label={t("toolbar.unsavedChanges")}
              />
            )}
          </Button>
        </TooltipTrigger>
        <TooltipContent>
          {t("common.save")} ({SHORTCUTS.save.label})
        </TooltipContent>
      </Tooltip>
    );
  }
  return (
    <Button variant="outline" size="sm" disabled>
      <Save /> {t("common.save")}
    </Button>
  );
}
