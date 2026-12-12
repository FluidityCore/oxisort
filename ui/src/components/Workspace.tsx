import { useMemo, useState, type Dispatch } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { IssuesPanel } from "@/components/issues/IssuesPanel";
import { MissingModsDialog } from "@/components/issues/MissingModsDialog";
import { DeleteModsDialog } from "@/components/mods/DeleteModsDialog";
import { ModContextMenu } from "@/components/mods/ModContextMenu";
import { ModDetails } from "@/components/mods/ModDetails";
import { ModDnd } from "@/components/mods/ModDnd";
import { ModNoteDialog } from "@/components/mods/ModNoteDialog";
import { ModOptionsDialog } from "@/components/mods/ModOptionsDialog";
import { WorkspacePanels } from "@/components/WorkspacePanels";
import { ModListPanel, type DividerList } from "@/components/mods/ModListPanel";
import { TranslationBar } from "@/components/mods/TranslationBar";
import { UnsubscribeModsDialog } from "@/components/mods/UnsubscribeModsDialog";
import { CleanTexturesDialog } from "@/components/textures/CleanTexturesDialog";
import { useCatalogEntries, useOpenCatalogPage } from "@/hooks/useCatalog";
import { useDeleteMods } from "@/hooks/useDeleteMods";
import { useOpenInEditor } from "@/hooks/useExternalEditor";
import { useModOptions } from "@/hooks/useModOptions";
import { useIssues } from "@/hooks/useIssues";
import { useNoVersionWarningVersion } from "@/hooks/useNoVersionWarning";
import type { ListKeyActions } from "@/hooks/useListKeys";
import { useModNotes } from "@/hooks/useModNotes";
import { useOpenModUrl } from "@/hooks/useModPages";
import { useRecentView } from "@/hooks/useRecentView";
import { useGitMods } from "@/hooks/useGitMods";
import { useAddTranslations, useTranslationStatus } from "@/hooks/useTranslations";
import type { GithubMods } from "@/hooks/useGithubMods";
import type { Replacements } from "@/hooks/useReplacements";
import type { SteamCmdDownload } from "@/hooks/useSteamCmdDownload";
import type { ToddsRun } from "@/hooks/useToddsRun";
import type { UserRulesEditor } from "@/hooks/useUserRules";
import { useUnsubscribeMods } from "@/hooks/useUnsubscribeMods";
import { rulesForMod } from "@/lib/communityRules";
import { savedDifferences } from "@/lib/lastSave";
import { isDeletable, modsOf } from "@/lib/modActions";
import { describeError, groupIssues } from "@/lib/messages";
import { ignoreEntry } from "@/lib/userRules";
import type { InactiveSort } from "@/lib/modSort";
import type { ModUpdate, ScanIssue } from "@/lib/types";
import { translationNames } from "@/lib/translations";
import { saveSort } from "@/lib/sortPreference";
import { hasInactiveDependencies, missingDependencies } from "@/lib/missing";
import { newDividerId } from "@/state/dividers";
import type { ListName, ModListAction, ReadyState, SelectMode } from "@/state/modListReducer";

type WorkspaceProps = {
  gameId: string;
  state: ReadyState;
  dispatch: Dispatch<ModListAction>;
  missingOpen: boolean;
  onMissingOpenChange: (open: boolean) => void;
  /** Scans the game again after mods were removed (asking before discarding unsaved changes). */
  onModsRemoved: () => void;
  /** Unreadable mod folders the user hasn't ignored. */
  unreadable: ScanIssue[];
  onActivateDependencies: () => void;
  replacements: Replacements;
  github: GithubMods;
  userRules: UserRulesEditor;
  steamcmd: SteamCmdDownload;
  textures: ToddsRun;
  /** Ids of the mods of the latest save, when the list is compared with it. */
  lastSave: ReadonlySet<string> | null;
  /** How many days back a mod counts as recently updated. */
  recentDays: number;
  /** Mods the last update check found a newer Workshop version of. */
  updates: ModUpdate[];
  /** The game decides the load order: the active list can't be reordered. */
  fixedOrder: boolean;
};

/** Inactive and active lists, details of the selected mod and the issues panel. */
export function Workspace(props: WorkspaceProps) {
  const { t } = useTranslation();
  const { gameId, state, dispatch, missingOpen, onMissingOpenChange, onModsRemoved } = props;
  const { replacements, userRules, steamcmd, textures } = props;
  const save = useLastSaveView(state, props.lastSave);
  const listVersion = useNoVersionWarningVersion();
  const recent = useRecentView(gameId, state, props.recentDays, props.updates);
  const issues = useIssues(gameId, state.active, userRules.revision + listVersion);
  const issuesById = useMemo(() => groupIssues(issues), [issues]);
  const dependencies = useMemo(
    () => missingDependencies(issues, state.mods, state.missing),
    [issues, state.mods, state.missing],
  );
  const missingIds = useMemo(
    () => [...state.missing, ...dependencies.map(({ id }) => id)],
    [state.missing, dependencies],
  );
  const catalog = useCatalogEntries(gameId, missingIds);
  const openWorkshop = useOpenCatalogPage(gameId);
  const translationStatus = useTranslationStatus(gameId, state.scan);
  const addTranslations = useAddTranslations(gameId, state, dispatch);
  const { found } = translationStatus;
  const translations = useMemo(
    () =>
      found?.state === "Found"
        ? translationNames(found.pairs, (id) => state.mods[id]?.name ?? id)
        : undefined,
    [found, state.mods],
  );
  const changeInactiveSort = (sort: InactiveSort) => {
    saveSort(sort);
    dispatch({ type: "sortInactive", sort });
  };
  const select = (id: string) => dispatch({ type: "select", id });
  const selectRow = (id: string, mode: SelectMode, order: string[]) =>
    dispatch({ type: "select", id, mode, order });
  const selection = useMemo(() => new Set(state.selection), [state.selection]);
  const saveNote = useModNotes(gameId, dispatch);
  const [notesFor, setNotesFor] = useState<string | null>(null);
  const dividers = useDividerList(state, dispatch);
  const deletion = useDeleteMods(gameId, onModsRemoved);
  const keys = useListKeyActions(state, dispatch, deletion.request);
  const git = useGitMods(gameId, state.scan, onModsRemoved);
  const unsubscription = useUnsubscribeMods(gameId, state.mods, onModsRemoved);
  const modOptions = useModOptions(gameId, state.scan, state.mods, steamcmd, onModsRemoved);
  const editor = useOpenInEditor(gameId);
  const openFolder = async (id: string) => {
    const result = await commands.openModFolder(gameId, id);
    if (result.status === "error") toast.error(describeError(result.error));
  };
  const openUrl = useOpenModUrl(gameId);
  const shared = {
    gameId,
    mods: state.mods,
    notes: state.notes,
    issues: issuesById,
    stats: recent.stats,
    recentDays: props.recentDays,
    onChangelog: recent.openChangelog,
    selection,
    translations,
    onSelect: selectRow,
    lastSave: save.ids,
    onlyIds: intersection(save.onlyIds, recent.onlyIds),
  };

  const menu = {
    state,
    dispatch,
    onOpenFolder: (id: string) => void openFolder(id),
    onOpenUrl: (id: string) => void openUrl(id),
    onOpenInEditor: (id: string) => void editor.openMod(id),
    onDelete: deletion.request,
    onUnsubscribe: unsubscription.request,
    onEditRules: userRules.show,
    onEditNotes: setNotesFor,
    onUpdateGit: (id: string) => void git.update(id),
    gitIds: git.ids,
    gitUpdating: git.updating,
    texturesSupported: textures.supported,
    onOptimizeTextures: textures.optimize,
    onCleanTextures: textures.clean,
    modOptions: {
      steamcmdItems: modOptions.steamcmdItems,
      steam: steamcmd.supported,
      textures: textures.supported,
      onOption: modOptions.request,
    },
  };

  return (
    <>
      <TranslationBar
        shown={translationStatus.shown}
        catalogNeeded={found?.state === "CatalogNeeded"}
        onToggle={translationStatus.toggle}
        onAdd={() => void addTranslations()}
      />
      <main className="flex min-h-0 flex-1">
        <ModDnd
          active={state.active}
          inactive={state.inactive}
          dividers={state.dividers}
          selection={state.selection}
          dispatch={dispatch}
          disabled={props.fixedOrder}
        >
          <WorkspacePanels
            inactive={
              <ModContextMenu {...menu}>
                <ModListPanel
                  {...shared}
                  title={t("app.workspace.inactive")}
                  list="inactive"
                  ids={state.inactive}
                  toggle="activate"
                  keys={keys.inactive}
                  sort={state.inactiveSort}
                  onSortChange={changeInactiveSort}
                  onToggle={(id) => dispatch({ type: "activate", id })}
                />
              </ModContextMenu>
            }
            active={
              <ModContextMenu {...menu}>
                <ModListPanel
                  {...shared}
                  title={t("app.workspace.active")}
                  list="active"
                  ids={state.active}
                  dividers={dividers}
                  toggle="deactivate"
                  keys={keys.active}
                  note={props.fixedOrder ? t("mods.listPanel.gameDecidesOrder") : undefined}
                  onToggle={(id) => dispatch({ type: "deactivate", id })}
                />
              </ModContextMenu>
            }
            details={
              <ModDetails
                gameId={gameId}
                mod={state.selected ? state.mods[state.selected] : null}
                mods={state.mods}
                copies={state.selected ? state.copies[state.selected] : undefined}
                issues={state.selected ? issuesById[state.selected] : undefined}
                community={
                  state.selected ? rulesForMod(state.scan.community_rules, state.selected) : null
                }
                size={state.selected ? state.stats?.[state.selected]?.size : undefined}
                onOpenFolder={(id) => void openFolder(id)}
                onOpenUrl={(id) => void openUrl(id)}
                catalog={catalog}
                onOpenWorkshop={(id) => void openWorkshop(id)}
                replacement={state.selected ? replacements.byMod[state.selected] : undefined}
                onOpenReplacement={(id) => void replacements.openPage(id)}
                github={state.selected ? props.github.byId[state.selected] : undefined}
                onChangeVersion={(found) => props.github.setTarget({ kind: "switch", mod: found })}
                note={state.selected ? state.notes[state.selected] : undefined}
                onNoteChange={(id, note) => void saveNote(id, note)}
              />
            }
          />
        </ModDnd>
      </main>
      <IssuesPanel
        issues={issues}
        scanIssues={props.unreadable}
        mods={state.mods}
        catalog={catalog}
        missingCount={state.missing.length + dependencies.length}
        ignoredCount={userRules.ignored.length}
        lastSave={save.counter}
        recent={recent.counter}
        onSelect={select}
        onIgnore={(issue, scope) => void userRules.ignore(ignoreEntry(issue, scope))}
        onShowIgnored={() => userRules.show()}
        canActivateDependencies={hasInactiveDependencies(issues)}
        onShowMissing={() => onMissingOpenChange(true)}
        onActivateDependencies={props.onActivateDependencies}
      />
      <MissingModsDialog
        gameId={gameId}
        open={missingOpen}
        onOpenChange={onMissingOpenChange}
        missing={state.missing}
        dependencies={dependencies}
        catalog={catalog}
        onOpenWorkshop={(id) => void openWorkshop(id)}
        onDownload={steamcmd.supported ? steamcmd.start : undefined}
        dispatch={dispatch}
      />
      <ModNoteDialog
        mod={notesFor ? (state.mods[notesFor] ?? null) : null}
        note={notesFor ? state.notes[notesFor] : undefined}
        onChange={(id, note) => void saveNote(id, note)}
        onClose={() => setNotesFor(null)}
      />
      <DeleteModsDialog deletion={deletion} mods={state.mods} />
      <UnsubscribeModsDialog
        unsubscription={unsubscription}
        mods={state.mods}
        active={state.active}
      />
      <ModOptionsDialog
        options={modOptions}
        mods={state.mods}
        active={state.active}
        textures={textures.supported}
      />
      <CleanTexturesDialog run={textures} mods={state.mods} />
    </>
  );
}

/** The ids in both sets; a set that is `undefined` puts no condition. */
function intersection(a?: ReadonlySet<string>, b?: ReadonlySet<string>) {
  if (!a || !b) return a ?? b;
  return new Set([...a].filter((id) => b.has(id)));
}

/** The latest save's mods, how many of the list's differ from them, and the filter to those. */
function useLastSaveView(state: ReadyState, ids: ReadonlySet<string> | null) {
  const [only, setOnly] = useState(false);
  const { active, inactive, mods } = state;
  const differences = useMemo(
    () =>
      savedDifferences(
        active.filter((id) => id in mods),
        inactive,
        ids ?? undefined,
      ),
    [active, inactive, mods, ids],
  );
  const filtering = only && differences.size > 0;
  return {
    ids: ids ?? undefined,
    onlyIds: filtering ? differences : undefined,
    counter:
      differences.size > 0
        ? { count: differences.size, on: filtering, onToggle: () => setOnly(!only) }
        : undefined,
  };
}

/** The active list's dividers with what the list can do with them. */
function useDividerList(state: ReadyState, dispatch: Dispatch<ModListAction>): DividerList {
  const { t } = useTranslation();
  const { dividers, collapsed, active, selected } = state;
  return useMemo(() => {
    // A new divider goes above the selected active mod, else at the end of the list.
    const above = selected !== null && active.includes(selected) ? selected : null;
    const add = () => {
      const placement = above === null ? "end" : { above };
      dispatch({
        type: "addDivider",
        id: newDividerId(),
        name: t("app.workspace.newDivider"),
        placement,
      });
    };
    return {
      items: dividers,
      collapsed: new Set(collapsed),
      onAdd: add,
      onRename: (id, name) => dispatch({ type: "renameDivider", id, name }),
      onRemove: (id) => dispatch({ type: "removeDivider", id }),
      onToggle: (id) => dispatch({ type: "toggleDivider", id }),
    };
  }, [dividers, collapsed, active, selected, dispatch, t]);
}

/** What the list keys do in each list: move the selected mods across, or delete them. */
function useListKeyActions(
  state: ReadyState,
  dispatch: Dispatch<ModListAction>,
  requestDelete: (ids: string[]) => void,
): Record<ListName, ListKeyActions> {
  const { selected, mods } = state;
  return useMemo(() => {
    const onDelete = (ids: string[]) =>
      requestDelete(
        modsOf(ids, mods)
          .filter(isDeletable)
          .map((mod) => mod.id.id),
      );
    return {
      inactive: { selected, onDelete, onMove: (ids) => dispatch({ type: "activateMany", ids }) },
      active: { selected, onDelete, onMove: (ids) => dispatch({ type: "deactivateMany", ids }) },
    };
  }, [selected, mods, dispatch, requestDelete]);
}
