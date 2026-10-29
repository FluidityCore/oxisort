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
    <header className="flex flex-wrap items-center gap-x-3 gap-y-1 border-b px-3 py-1.5">
      <h1 className="font-semibold">Oxisort</h1>
      <GameSelect games={props.games} gameId={props.gameId} onSelect={props.onSelectGame} />
      <InstanceSelect gameId={props.gameId} onSelect={props.onSelectGame} />
      <ToolbarMenus {...props} />
      {scan && <GameSummary scan={scan} />}
      <DailyActions {...props} />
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
    <div className="ml-auto flex gap-2">
      <Button variant="outline" size="sm" onClick={props.onRescan} disabled={busy}>
        <RefreshCw /> {t("toolbar.rescan")}
      </Button>
      <Button size="sm" onClick={props.onSort} disabled={busy || !scan}>
        <ArrowDownUp /> {t("toolbar.sort")}
      </Button>
      <SaveButton canSave={!busy && scan !== null} unsaved={props.unsaved} onSave={props.onSave} />
      <Button size="sm" onClick={props.onLaunch} disabled={busy || !scan || props.launching}>
        <Play /> {t("toolbar.play")}
      </Button>
    </div>
  );
}

/** Game version and folder of the scanned install. */
function GameSummary({ scan }: { scan: ScanResult }) {
  return (
    <p className="min-w-0 flex-1 basis-40 truncate text-xs text-muted-foreground">
      {scan.game_version ? `v${scan.game_version} · ` : ""}
      {scan.paths.game_dir}
    </p>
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
