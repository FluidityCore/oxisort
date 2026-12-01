import {
  ArrowDownUp,
  FileSearch,
  LayoutList,
  Package,
  Play,
  RefreshCw,
  Save,
  ScrollText,
  Wrench,
  type LucideIcon,
} from "lucide-react";
import { useTranslation } from "react-i18next";

import type { GameEntry } from "@/bindings";
import type { SharedList } from "@/bindings";
import { FileMenu } from "@/components/toolbar/FileMenu";
import { GameMemoryMeter } from "@/components/toolbar/GameMemoryMeter";
import { Breadcrumbs } from "@/components/library/Breadcrumbs";
import { TitleBarMenus } from "@/components/window/WindowFrame";
import { gameOf } from "@/lib/games";
import type { MainView } from "@/lib/viewNavigation";
import { HelpMenu } from "@/components/toolbar/HelpMenu";
import type { ListTestFolder } from "@/components/mods/ListTestDialog";
import { ModsMenu } from "@/components/toolbar/ModsMenu";
import { RulesMenu } from "@/components/toolbar/RulesMenu";
import { ToolsMenu } from "@/components/toolbar/ToolsMenu";
import { WorkshopMenu } from "@/components/toolbar/WorkshopMenu";
import { Button } from "@/components/ui/button";
import { Menubar } from "@/components/ui/menubar";
import { Separator } from "@/components/ui/separator";
import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import type { GithubMods } from "@/hooks/useGithubMods";
import type { PortalTab } from "@/hooks/usePortalDialog";
import type { Replacements } from "@/hooks/useReplacements";
import type { ToddsRun } from "@/hooks/useToddsRun";
import { SHORTCUTS } from "@/lib/shortcuts";
import type { ScanResult } from "@/lib/types";
import type { IntegrityPanel } from "@/hooks/useIntegrity";
import type { ModExchangeProps } from "@/hooks/useModExchange";

type ToolbarProps = ModExchangeProps & {
  activeIds: string[];
  games: GameEntry[];
  onSelectGame: (gameId: string) => void;
  onGames: () => void;
  onInstances: () => void;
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
  onSaveInto?: () => void;
  onAppend: () => void;
  onExport: () => void;
  onCopy: () => void;
  onHistory: () => void;
  onImportLink: (link: string) => Promise<boolean>;
  onShareRentry: () => Promise<SharedList | null>;
  onShareAnnotated: (
    includeComments: boolean,
    includePatches: boolean,
  ) => Promise<SharedList | null>;
  checkingUpdates: boolean;
  onCheckUpdates: () => void;
  updatingAll: boolean;
  onUpdateAll: () => void;
  launching: boolean;
  onLaunch: () => void;
  view: MainView;
  onViewChange: (view: MainView) => void;
  onTroubleshooting: () => void;
  onActivateDependencies: () => void;
  integrity: { duplicates: number; unreadable: number; onOpen: (panel: IntegrityPanel) => void };
  onClear: (removeExpansions: boolean) => void;
  onRestore: () => void;
  steamCmdSupported: boolean;
  /** The Workshop download list: how many items it holds, and a way to open it. */
  downloadList: { count: number; onOpen: () => void };
  replacements: Replacements;
  github: GithubMods;
  /** Opens the game's mod portal; the menu offers it only to games that have one. */
  onModPortal: (tab: PortalTab) => void;
  textures: ToddsRun;
};

export function Toolbar(props: ToolbarProps) {
  const { scan } = props;
  return (
    <header className="flex flex-col border-b">
      <TitleBarMenus>
        <ToolbarMenus {...props} />
      </TitleBarMenus>
      <div className="flex flex-wrap items-center gap-x-4 gap-y-1.5 bg-muted/40 px-3 py-1.5">
        <Breadcrumbs
          game={props.games.find((game) => game.id === gameOf(props.gameId))}
          gameId={props.gameId}
          onGames={props.onGames}
          onInstances={props.onInstances}
          onSelect={props.onSelectGame}
        />
        {scan && <GameSummary scan={scan} />}
        <DailyActions {...props} />
      </div>
      <ViewTabs view={props.view} onViewChange={props.onViewChange} />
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
        active={props.active}
        onNoteApplied={props.onNoteApplied}
        disabled={disabled}
        onImport={props.onImport}
        onImportSave={props.onImportSave}
        onAppend={props.onAppend}
        onExport={props.onExport}
        onSaveInto={props.onSaveInto}
        onCopy={props.onCopy}
        onHistory={props.onHistory}
        onImportLink={props.onImportLink}
        onShareRentry={props.onShareRentry}
        onShareAnnotated={props.onShareAnnotated}
        onSettings={props.onSettings}
      />
      <ModsMenu
        gameId={props.gameId}
        active={props.active}
        fileConflicts={props.games.some(
          (game) => game.id === gameOf(props.gameId) && game.file_conflicts,
        )}
        listTest={listTestOf(props.games.find((game) => game.id === gameOf(props.gameId)))}
        mods={scan?.report.mods ?? []}
        disabled={disabled}
        onModInstalled={props.onModInstalled}
        replacements={props.replacements}
        github={props.github}
        modPortal={props.games.some((game) => game.id === gameOf(props.gameId) && game.mod_portal)}
        onModPortal={props.onModPortal}
        checkingUpdates={props.checkingUpdates}
        onCheckUpdates={props.onCheckUpdates}
        updatingAll={props.updatingAll}
        onUpdateAll={props.onUpdateAll}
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
        activeIds={props.activeIds}
        steamCmdSupported={props.steamCmdSupported}
        downloadList={props.downloadList}
        scan={scan}
        onRescan={props.onRescan}
        onWorkshopItems={() => props.onViewChange("workshop")}
      />
      <ToolsMenu
        disabled={disabled}
        textures={props.textures}
        onOpenLog={() => props.onViewChange("log")}
        onTroubleshooting={props.onTroubleshooting}
        onFileSearch={() => props.onViewChange("files")}
      />
      <HelpMenu />
    </Menubar>
  );
}

function DailyActions(props: ToolbarProps) {
  const { t } = useTranslation();
  const { scan, busy } = props;
  return (
    <div className="ml-auto flex shrink-0 items-center gap-2">
      <Button variant="outline" size="sm" onClick={props.onRescan} disabled={busy}>
        <RefreshCw /> {t("toolbar.rescan")}
      </Button>
      <Separator orientation="vertical" className="h-5 self-center" />
      {!fixedOrder(props) && (
        <Button size="sm" onClick={props.onSort} disabled={busy || !scan}>
          <ArrowDownUp /> {t("toolbar.sort")}
        </Button>
      )}
      <SaveButton canSave={!busy && scan !== null} unsaved={props.unsaved} onSave={props.onSave} />
      <Separator orientation="vertical" className="h-5 self-center" />
      <GameMemoryMeter gameId={props.gameId} />
      <Button size="sm" onClick={props.onLaunch} disabled={busy || !scan || props.launching}>
        <Play /> {t("toolbar.play")}
      </Button>
    </div>
  );
}

const VIEWS = [
  { view: "mods", label: "toolbar.menu.mods", icon: LayoutList },
  { view: "log", label: "toolbar.log", icon: ScrollText },
  { view: "files", label: "toolbar.views.files", icon: FileSearch },
  { view: "workshop", label: "toolbar.views.workshop", icon: Package },
  { view: "patches", label: "toolbar.views.patches", icon: Wrench },
] as const satisfies readonly { view: MainView; label: string; icon: LucideIcon }[];

/** The main views of the open instance; Ctrl+L switches between Mods and Log too. */
function ViewTabs({ view, onViewChange }: Pick<ToolbarProps, "view" | "onViewChange">) {
  const { t } = useTranslation();
  return (
    <Tabs
      value={view}
      onValueChange={(next) => onViewChange(next as MainView)}
      className="gap-0 border-t px-3"
    >
      <TabsList variant="line" className="h-9">
        {VIEWS.map(({ view: value, label, icon: Icon }) => (
          <TabsTrigger key={value} value={value} className="px-3" {...shortcutOf(value, t(label))}>
            <Icon /> {t(label)}
          </TabsTrigger>
        ))}
      </TabsList>
    </Tabs>
  );
}

/** Whether the game decides the load order, so there is nothing to sort. */
function fixedOrder(props: ToolbarProps): boolean {
  return props.games.some((game) => game.id === gameOf(props.gameId) && game.fixed_order);
}

/** Mods and Log share Ctrl+L, which the tab's tooltip names. */
/** Whether `game` can test its list, and where: in its own private folder or the game's. */
function listTestOf(game: GameEntry | undefined): ListTestFolder | null {
  if (!game?.list_probe) return null;
  return game.private_data ? "private" : "game";
}

function shortcutOf(view: MainView, label: string) {
  if (view !== "mods" && view !== "log") return {};
  return { title: `${label} (${SHORTCUTS.log.label})`, "aria-keyshortcuts": "Control+L" };
}

/** Game version and folder of the scanned install; the folder shrinks first and shows in full on hover. */
function GameSummary({ scan }: { scan: ScanResult }) {
  const { game_version: version, paths } = scan;
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <p className="flex min-w-0 flex-1 items-baseline gap-1.5 text-xs text-muted-foreground">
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
