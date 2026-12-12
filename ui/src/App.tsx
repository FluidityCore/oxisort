import { useCallback, useEffect, useState, type Dispatch } from "react";
import { FolderCog, LoaderCircle } from "lucide-react";
import i18n from "i18next";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";

import type { GameEntry } from "@/bindings";

import { ViewErrorBoundary } from "@/components/ViewErrorBoundary";
import { useWindowTitle, WindowFrame } from "@/components/window/WindowFrame";
import { useInstanceTitle } from "@/hooks/useInstanceTitle";
import { Workspace } from "@/components/Workspace";
import { LogView } from "@/components/log/LogView";
import { HistoryDialog } from "@/components/history/HistoryDialog";
import { OtherListDialog } from "@/components/saves/OtherListDialog";
import { DamagedFileDialog } from "@/components/mods/DamagedFileDialog";
import { MissingOfficialDialog } from "@/components/mods/MissingOfficialDialog";
import { RunningSaveDialog } from "@/components/mods/RunningSaveDialog";
import { DiscardChangesDialog } from "@/components/settings/DiscardChangesDialog";
import { LaunchDialog } from "@/components/settings/LaunchDialog";
import { RunningGameDialog, ToddsFailedDialog } from "@/components/settings/RunningGameDialog";
import { SettingsDialog } from "@/components/settings/SettingsDialog";
import { SortReviewDialog } from "@/components/issues/SortReviewDialog";
import { Toolbar } from "@/components/toolbar/Toolbar";
import { RulesDialog } from "@/components/rules/RulesDialog";
import { PatchesView } from "@/components/patches/PatchesView";
import { FileSearchView } from "@/components/search/FileSearchView";
import { AcfView } from "@/components/workshop/AcfView";
import { TroubleshootingDialog } from "@/components/troubleshooting/TroubleshootingDialog";
import { Button } from "@/components/ui/button";
import { Toaster } from "@/components/ui/sonner";
import { TooltipProvider } from "@/components/ui/tooltip";
import { SteamCmdDialog } from "@/components/steamcmd/SteamCmdDialog";
import { DownloadListDialog } from "@/components/workshop/DownloadListDialog";
import { ToddsDialog } from "@/components/textures/ToddsDialog";
import { GithubModsDialog } from "@/components/github/GithubModsDialog";
import { DropOverlay } from "@/components/portal/DropOverlay";
import { PortalDialog } from "@/components/portal/PortalDialog";
import { GithubReleaseDialog } from "@/components/github/GithubReleaseDialog";
import { UpdatesDialog } from "@/components/updates/UpdatesDialog";
import { useActivateDependencies } from "@/hooks/useActivateDependencies";
import { usePatchReviewNotice, usePatches } from "@/hooks/usePatches";
import { BlacklistDialog } from "@/components/workshop/BlacklistDialog";
import { useCommunityRules } from "@/hooks/useCommunityRules";
import { useStartupDatabaseUpdate } from "@/hooks/useDatabaseUpdate";
import { useStartupOrphanCleanup } from "@/hooks/useOrphanTextures";
import { useStartupAppUpdate } from "@/hooks/useAppUpdate";
import { GameBackdrop } from "@/components/library/GameBackdrop";
import { GamesScreen } from "@/components/library/GamesScreen";
import { InstancesScreen } from "@/components/library/InstancesScreen";
import { gameOf } from "@/lib/games";
import { useLaunchOnReady } from "@/hooks/useLaunchOnReady";
import { useGames } from "@/hooks/useGames";
import { useGithubMods, type GithubMods } from "@/hooks/useGithubMods";
import { useDownloadOffers } from "@/hooks/useDownloadOffers";
import { useModPortal } from "@/hooks/useModPortal";
import { useHistoryDialog } from "@/hooks/useHistoryDialog";
import { useLaunch } from "@/hooks/useLaunch";
import { useLaunchLogNotice } from "@/hooks/useLaunchLogNotice";
import { useModList } from "@/hooks/useModList";
import { foldersChanged, modRootsKey, useModFolderWatch } from "@/hooks/useModFolderWatch";
import { useModListFiles } from "@/hooks/useModListFiles";
import { useOtherListPicker } from "@/hooks/useOtherListPicker";
import { SharedNotesDialog } from "@/components/mods/SharedNotesDialog";
import { useModUpdates } from "@/hooks/useModUpdates";
import { useOfficialContentCheck } from "@/hooks/useOfficialContentCheck";
import { useRunningSaveGuard } from "@/hooks/useRunningSaveGuard";
import { useSteamCmdDownload, type SteamCmdDownload } from "@/hooks/useSteamCmdDownload";
import { useWorkshopDownloads } from "@/hooks/useWorkshopDownloads";
import { useReplacements, type Replacements } from "@/hooks/useReplacements";
import { useToddsRun, type ToddsRun } from "@/hooks/useToddsRun";
import { useSystemTheme } from "@/hooks/useSystemTheme";
import { useFileSearch } from "@/hooks/useFileSearch";
import { useFolderStats } from "@/hooks/useFolderStats";
import { useTroubleshooting } from "@/hooks/useTroubleshooting";
import { useShortcuts } from "@/hooks/useShortcuts";
import { usePendingImport } from "@/hooks/usePendingImport";
import { useSortReview } from "@/hooks/useSortReview";
import { useIntegrity } from "@/hooks/useIntegrity";
import { useLastSave } from "@/hooks/useLastSave";
import { LoadTimesProvider, useReloadLoadTimes } from "@/hooks/useLoadTimes";
import { useRecentDays } from "@/hooks/useRecentDays";
import { IntegrityDialogs } from "@/components/integrity/IntegrityDialogs";
import { useUnsavedGuard } from "@/hooks/useUnsavedGuard";
import { useUserRules, type UserRulesEditor } from "@/hooks/useUserRules";
import { focusSearch, isTypingTarget, overlayOpen } from "@/lib/listFocus";
import { logEscapeAction, type MainView } from "@/lib/viewNavigation";
import type { ModUpdate, ModsById, ScanIssue } from "@/lib/types";
import { hasUnsavedChanges, type ModListAction, type ModListState } from "@/state/modListReducer";

export function App() {
  // Subscribes the whole tree to the language, so it re-renders when it changes.
  useTranslation();
  useSystemTheme();
  useStartupAppUpdate();
  return (
    <TooltipProvider>
      <WindowFrame>
        <ViewErrorBoundary>
          <GameScreen />
        </ViewErrorBoundary>
      </WindowFrame>
      <BlacklistDialog />
      <Toaster />
    </TooltipProvider>
  );
}

/** Three local screens; the manager still remounts per instance. */
function GameScreen() {
  const games = useGames();
  const { state } = games;
  if (state.status !== "ready")
    return <GameScreenStatus message={state.status === "error" ? state.message : undefined} />;
  return (
    <>
      {state.screen !== "games" && (
        <GameBackdrop key={gameOf(state.gameId)} gameId={gameOf(state.gameId)} />
      )}
      <LibraryScreens {...games} state={state} />
    </>
  );
}

type Games = ReturnType<typeof useGames>;
type LibraryProps = Omit<Games, "state"> & {
  state: Extract<Games["state"], { status: "ready" }>;
};

/** The games, the instances of one game, or the mod manager of one instance. */
function LibraryScreens({ state, select, browse, refresh }: LibraryProps) {
  const onGames = () => browse("games");
  if (state.screen === "games")
    return (
      <GamesScreen
        games={state.games}
        onOpen={(id) => browse("instances", id)}
        onOpenInstance={(key, launch) => void select(key, launch)}
        onRefresh={() => void refresh()}
      />
    );
  const game = state.games.find((entry) => entry.id === gameOf(state.gameId));
  if (state.screen === "instances" && game)
    return (
      <InstancesScreen
        key={game.id}
        game={game}
        onGames={onGames}
        onOpen={(key, launch) => void select(key, launch)}
        onRefresh={() => void refresh()}
      />
    );
  return (
    <LoadTimesProvider gameId={state.gameId}>
      <ModManager
        key={state.gameId}
        gameId={state.gameId}
        games={state.games}
        launchOnReady={state.launch}
        onSelectGame={(key) => void select(key)}
        onGames={onGames}
        onInstances={() => browse("instances", gameOf(state.gameId))}
      />
    </LoadTimesProvider>
  );
}

function GameScreenStatus({ message }: { message?: string }) {
  const { t } = useTranslation();
  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <Centered>
        {message ?? (
          <>
            <LoaderCircle className="animate-spin" /> {t("common.loading")}
          </>
        )}
      </Centered>
    </div>
  );
}

const NO_ACTIVE: string[] = [];
const NO_MODS: ModsById = {};

/** Every hook the mod manager screen needs, wired together. */
function useModManager(gameId: string, onShowMissing: () => void, fixedOrder: boolean) {
  const list = useModList(gameId, onShowMissing, fixedOrder);
  const unsaved = hasUnsavedChanges(list.state);
  const unsavedGuard = useUnsavedGuard(unsaved);
  const rescan = () => unsavedGuard.guard(() => void list.scan());
  const rules = useCommunityRules(gameId, rescan);
  useStartupDatabaseUpdate(gameId, list.state.status !== "loading", rescan);
  const runningSave = useRunningSaveGuard(gameId, list.save);
  const officialContent = useOfficialContentCheck(list.state, runningSave.request);
  const ready = list.state.status === "ready" ? list.state : null;
  useFolderStats(gameId, ready?.scan ?? null, list.dispatch);
  useModFolderWatch(gameId, modRootsKey(ready?.scan ?? null), () =>
    foldersChanged({
      loading: list.state.status === "loading",
      unsaved,
      scan: () => void list.scan(),
      rescan,
    }),
  );
  const files = useModListFiles(gameId, ready, list.dispatch, onShowMissing);
  const history = useHistoryDialog(list.state, list.dispatch, unsavedGuard.guard);
  const troubleshooting = useTroubleshooting(gameId, rescan);
  const fileSearch = useFileSearch(gameId, ready);
  const replacements = useReplacements(gameId, ready?.scan ?? null);
  const userRules = useUserRules(gameId);
  const github = useGithubMods(gameId, ready?.scan ?? null, rescan);
  const steamcmd = useSteamCmdDownload(gameId, rescan);
  const downloads = useWorkshopDownloads(gameId, steamcmd, rescan);
  const updates = useModUpdates(gameId, list.state.status === "ready", steamcmd, rescan);
  const activeMods = ready?.active.filter((id) => id in ready.mods) ?? [];
  const textures = useToddsRun(gameId, activeMods, ready ? Object.keys(ready.mods) : NO_ACTIVE);
  const launch = useLaunch(gameId, unsaved, list.save, textures.beforeLaunch);
  useStartupOrphanCleanup(gameId, list.state.status === "ready");
  const activateDependencies = useActivateDependencies(
    gameId,
    ready?.active ?? NO_ACTIVE,
    list.dispatch,
    () => void list.sort(),
  );
  const sortReview = useSortReview(gameId, ready, list.dispatch, list.sort);
  usePendingImport(gameId, ready, {
    notes: files.sharedNotes,
    onShowMissing,
    onSort: () => void sortReview.request(),
  });
  const integrity = useIntegrity(gameId, ready);
  const lastSave = useLastSave(gameId, ready?.scan ?? null);
  useReloadLoadTimes(ready?.scan ?? null);
  const recentDays = useRecentDays(gameId);
  return {
    ...list,
    ...unsavedGuard,
    unsaved,
    rescan,
    rules,
    launch,
    officialContent,
    runningSave,
    files,
    history,
    updates,
    troubleshooting,
    fileSearch,
    replacements,
    userRules,
    github,
    steamcmd,
    downloads,
    textures,
    activateDependencies,
    sortReview,
    integrity,
    lastSave,
    recentDays,
  };
}

type ModManagerProps = {
  gameId: string;
  games: GameEntry[];
  onSelectGame: (gameId: string) => void;
  onGames: () => void;
  onInstances: () => void;
  launchOnReady: boolean;
};

function ModManager({
  gameId,
  games,
  onSelectGame,
  onGames,
  onInstances,
  launchOnReady,
}: ModManagerProps) {
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [missingOpen, setMissingOpen] = useState(false);
  const [view, setView] = useState<MainView>("mods");
  const [logTarget, setLogTarget] = useState<{ name: string; at: number } | null>(null);
  const showMissing = useCallback(() => setMissingOpen(true), []);
  const fixedOrder = games.some((game) => game.id === gameOf(gameId) && game.fixed_order);
  const hasPortal = games.some((game) => game.id === gameOf(gameId) && game.mod_portal);
  const {
    state,
    dispatch,
    scan,
    sort,
    unsaved,
    rescan,
    rules,
    launch,
    officialContent,
    runningSave,
    damaged,
    regenerate,
    dismissDamaged,
    files,
    history,
    updates,
    troubleshooting,
    fileSearch,
    replacements,
    userRules,
    github,
    steamcmd,
    downloads,
    textures,
    activateDependencies,
    sortReview,
    integrity,
    lastSave,
    recentDays,
    ...discard
  } = useModManager(gameId, showMissing, fixedOrder);
  useLaunchLogNotice(gameId, launch.lastLaunch, (name) => {
    setLogTarget({ name, at: Date.now() });
    changeView("log");
  });
  const portal = useModPortal(gameId, hasPortal, rescan);
  useDownloadOffers(gameId, hasPortal, settingsOpen, rescan);
  const listReady = state.status === "ready";
  /** The Files tab keeps its results while hidden, but a search still running stops. */
  function changeView(next: MainView) {
    setView(next);
    fileSearch.setOpen(next === "files");
  }
  // A new patch mod isn't in any list: rescan (asking before dropping unsaved changes) and activate it.
  const patches = usePatches(gameId, state.status === "ready", (id) =>
    discard.guard(() => {
      void scan().then(() => {
        dispatch({ type: "activate", id });
        toast.info(i18n.t("patches.activated"));
      });
    }),
  );
  usePatchReviewNotice(patches, state.status === "ready" ? state.scan : null, () =>
    changeView("patches"),
  );
  // A list imported with patches installs them without telling the view.
  const refreshPatches = patches.refresh;
  useEffect(() => {
    if (view === "patches") void refreshPatches();
  }, [view, refreshPatches]);
  useWindowTitle(useInstanceTitle(gameId, true));
  useLaunchOnReady(launchOnReady, listReady, launch.request);
  const openSettings = () => setSettingsOpen(true);
  const importList = () => discard.guard(() => void files.importList());
  // Games that keep lists in their saves and servers offer those to pick from, with the changes.
  const keepsOtherLists = games.some((game) => game.id === gameOf(gameId) && game.other_lists);
  const otherLists = useOtherListPicker(gameId, state.status === "ready" ? state : null, files);
  const importSave = () =>
    discard.guard(() => void (keepsOtherLists ? otherLists.show("import") : files.importSave()));
  const appendList = () => void files.appendList();
  const exportList = () => void files.exportList();
  const saveInto = keepsOtherLists ? () => void otherLists.show("saveInto") : undefined;
  const saveList = officialContent.request;
  // The same conditions as the toolbar's buttons and menu items.
  useShortcuts({
    open: listReady ? importList : undefined,
    append: listReady ? appendList : undefined,
    export: listReady ? exportList : undefined,
    save: listReady ? saveList : undefined,
    settings: openSettings,
    search: focusSearch,
    log: () => changeView(view === "log" ? "mods" : "log"),
  });
  useEffect(() => {
    if (view === "mods") return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== "Escape" || event.repeat) return;
      const target = event.target;
      const field = isTypingTarget(target) ? target : null;
      const text =
        field instanceof HTMLInputElement || field instanceof HTMLTextAreaElement
          ? field.value
          : field instanceof HTMLElement && field.isContentEditable
            ? (field.textContent ?? "")
            : "";
      const action = logEscapeAction(overlayOpen(), text.length > 0);
      if (action === "ignore") return;
      if (action === "clear-field" && field instanceof HTMLElement) {
        event.preventDefault();
        if (field instanceof HTMLInputElement || field instanceof HTMLTextAreaElement) {
          const setter = Object.getOwnPropertyDescriptor(
            Object.getPrototypeOf(field),
            "value",
          )?.set;
          setter?.call(field, "");
          field.dispatchEvent(new Event("input", { bubbles: true }));
        } else if (field.isContentEditable) {
          field.textContent = "";
          field.dispatchEvent(new Event("input", { bubbles: true }));
        }
        field.blur();
        return;
      }
      setView("mods");
      fileSearch.setOpen(false);
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [view, fileSearch]);

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <Toolbar
        gameId={gameId}
        activeIds={state.status === "ready" ? state.active : NO_ACTIVE}
        active={state.status === "ready" ? state.active : NO_ACTIVE}
        onNoteApplied={(id, note) => dispatch({ type: "setNote", id, note })}
        games={games}
        onSelectGame={(next) => discard.guard(() => onSelectGame(next))}
        onGames={() => discard.guard(onGames)}
        onInstances={() => discard.guard(onInstances)}
        scan={state.status === "ready" ? state.scan : null}
        busy={state.status === "loading"}
        unsaved={unsaved}
        onRescan={rescan}
        onModInstalled={rescan}
        onModPortal={portal.show}
        onSort={() => void sortReview.request()}
        onSave={saveList}
        onSettings={openSettings}
        updatingRules={rules.updating}
        onUpdateRules={() => void rules.update()}
        onEditRules={() => userRules.show()}
        onImport={importList}
        onImportSave={importSave}
        onAppend={appendList}
        onExport={exportList}
        onSaveInto={saveInto}
        onCopy={() => void files.copyList()}
        onHistory={() => history.setOpen(true)}
        onImportLink={(link) => files.importLink(link)}
        onShareRentry={() => files.shareRentry()}
        onShareAnnotated={files.shareAnnotated}
        checkingUpdates={updates.checking}
        onCheckUpdates={() => void updates.check()}
        updatingAll={updates.checking || updates.updating}
        onUpdateAll={() => void updates.checkAndUpdate()}
        launching={launch.launching}
        onLaunch={launch.request}
        view={view}
        onViewChange={changeView}
        onTroubleshooting={() => troubleshooting.setOpen(true)}
        onActivateDependencies={() => void activateDependencies()}
        integrity={{
          duplicates: integrity.duplicates.length,
          unreadable: integrity.unreadable.length,
          onOpen: integrity.setOpen,
        }}
        onClear={(removeExpansions) => dispatch({ type: "clear", removeExpansions })}
        onRestore={() => dispatch({ type: "restore" })}
        steamCmdSupported={steamcmd.supported}
        downloadList={{ count: downloads.entries.length, onOpen: () => downloads.setOpen(true) }}
        replacements={replacements}
        github={github}
        textures={textures}
      />
      <ViewErrorBoundary resetKeys={[view, gameId]}>
        {view === "patches" ? (
          <PatchesView patches={patches} mods={state.status === "ready" ? state.mods : NO_MODS} />
        ) : view === "files" ? (
          <FileSearchView
            search={fileSearch}
            mods={state.status === "ready" ? state.mods : NO_MODS}
          />
        ) : view === "workshop" ? (
          <AcfView
            gameId={gameId}
            scan={state.status === "ready" ? state.scan : null}
            onRescan={rescan}
          />
        ) : view === "log" ? (
          <LogView
            key={logTarget?.at ?? gameId}
            initialFile={logTarget?.name}
            gameId={gameId}
            mods={state.status === "ready" ? state.mods : undefined}
            updateSources={{
              stats: state.status === "ready" ? state.stats : null,
              days: recentDays.days,
              updates: updates.updates,
            }}
            onGoToMod={(id) => {
              dispatch({ type: "select", id });
              changeView("mods");
            }}
          />
        ) : (
          <Body
            gameId={gameId}
            state={state}
            dispatch={dispatch}
            onRescan={scan}
            onSettings={() => setSettingsOpen(true)}
            missingOpen={missingOpen}
            onMissingOpenChange={setMissingOpen}
            onModsRemoved={rescan}
            unreadable={integrity.unreadable}
            onActivateDependencies={() => void activateDependencies()}
            replacements={replacements}
            github={github}
            userRules={userRules}
            steamcmd={steamcmd}
            textures={textures}
            lastSave={lastSave.ids}
            recentDays={recentDays.days}
            updates={updates.updates}
            fixedOrder={fixedOrder}
          />
        )}
      </ViewErrorBoundary>
      <SharedNotesDialog
        review={files.sharedNotes}
        mods={state.status === "ready" ? state.mods : NO_MODS}
      />
      <SettingsDialog
        gameId={gameId}
        paths={state.status === "ready" ? state.scan.paths : null}
        open={settingsOpen}
        onOpenChange={setSettingsOpen}
        onFolderChanged={rescan}
        onCompareSaveChanged={lastSave.setEnabled}
        onRecentDaysChanged={recentDays.setDays}
      />
      <HistoryDialog
        gameId={gameId}
        open={history.open}
        onOpenChange={history.setOpen}
        current={history.current}
        mods={history.mods}
        onRestore={history.restore}
      />
      <OtherListDialog picker={otherLists} />
      <UpdatesDialog
        open={updates.open}
        onOpenChange={updates.setOpen}
        updates={updates.updates}
        githubUpdates={updates.githubUpdates}
        updating={updates.updating}
        onUpdateAll={() => updates.updateAll()}
        onOpenPage={(modId) => void updates.openPage(modId)}
        onUpdate={steamcmd.supported ? steamcmd.start : undefined}
      />
      <SteamCmdDialog download={steamcmd} />
      <DownloadListDialog downloads={downloads} />
      {portal.tab && (
        <PortalDialog
          gameId={gameId}
          tab={portal.tab}
          onOpenChange={(open) => !open && portal.show(null)}
          onInstalled={rescan}
        />
      )}
      {portal.dropping && <DropOverlay />}
      <GithubModsDialog github={github} />
      <GithubReleaseDialog github={github} />
      {state.status === "ready" && (
        <SortReviewDialog
          gameId={gameId}
          review={sortReview}
          mods={state.mods}
          steamcmd={steamcmd}
        />
      )}
      {state.status === "ready" && (
        <IntegrityDialogs
          gameId={gameId}
          integrity={integrity}
          roots={state.scan.paths.mod_roots}
          onDeleted={rescan}
        />
      )}
      <ToddsDialog run={textures} />
      {state.status === "ready" && (
        <RulesDialog
          editor={userRules}
          mods={state.mods}
          community={state.scan.community_rules ?? null}
          onSort={() => void sort()}
        />
      )}
      <TroubleshootingDialog troubleshooting={troubleshooting} />
      <DiscardChangesDialog discard={discard} />
      <MissingOfficialDialog check={officialContent} />
      <RunningSaveDialog guard={runningSave} />
      <DamagedFileDialog save={{ damaged, regenerate, dismissDamaged }} />
      <LaunchDialog launch={launch} />
      <RunningGameDialog launch={launch} />
      <ToddsFailedDialog launch={launch} />
    </div>
  );
}

type BodyProps = {
  gameId: string;
  state: ModListState;
  dispatch: Dispatch<ModListAction>;
  onRescan: () => void;
  onSettings: () => void;
  missingOpen: boolean;
  onMissingOpenChange: (open: boolean) => void;
  onModsRemoved: () => void;
  /** Unreadable mod folders the user hasn't ignored. */
  unreadable: ScanIssue[];
  onActivateDependencies: () => void;
  replacements: Replacements;
  github: GithubMods;
  userRules: UserRulesEditor;
  steamcmd: SteamCmdDownload;
  textures: ToddsRun;
  lastSave: ReadonlySet<string> | null;
  recentDays: number;
  updates: ModUpdate[];
  fixedOrder: boolean;
};

function Body({ gameId, state, dispatch, onRescan, onSettings, ...missing }: BodyProps) {
  const { t } = useTranslation();
  if (state.status === "loading") {
    return (
      <Centered>
        <LoaderCircle className="animate-spin" /> {t("app.body.scanning")}
      </Centered>
    );
  }
  if (state.status === "error") {
    return (
      <Centered>
        <p>{state.message}</p>
        <div className="flex gap-2">
          <Button variant="outline" onClick={onSettings}>
            <FolderCog /> {t("app.body.setGameFolder")}
          </Button>
          <Button onClick={onRescan}>{t("app.body.tryAgain")}</Button>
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
