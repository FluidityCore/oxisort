import { useMemo, type Dispatch } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { IssuesPanel } from "@/components/issues/IssuesPanel";
import { MissingModsDialog } from "@/components/issues/MissingModsDialog";
import { DeleteModsDialog } from "@/components/mods/DeleteModsDialog";
import { ModContextMenu } from "@/components/mods/ModContextMenu";
import { ModDetails } from "@/components/mods/ModDetails";
import { ModDnd } from "@/components/mods/ModDnd";
import { ModListPanel } from "@/components/mods/ModListPanel";
import { TranslationBar } from "@/components/mods/TranslationBar";
import { UnsubscribeModsDialog } from "@/components/mods/UnsubscribeModsDialog";
import { useCatalogEntries, useOpenCatalogPage } from "@/hooks/useCatalog";
import { useActivateDependencies } from "@/hooks/useActivateDependencies";
import { useDeleteMods } from "@/hooks/useDeleteMods";
import { useFolderStats } from "@/hooks/useFolderStats";
import { useIssues } from "@/hooks/useIssues";
import { useAddTranslations, useTranslationStatus } from "@/hooks/useTranslations";
import type { Replacements } from "@/hooks/useReplacements";
import type { UserRulesEditor } from "@/hooks/useUserRules";
import { useUnsubscribeMods } from "@/hooks/useUnsubscribeMods";
import { rulesForMod } from "@/lib/communityRules";
import { describeError, groupIssues } from "@/lib/messages";
import { ignoreEntry } from "@/lib/userRules";
import type { InactiveSort } from "@/lib/modSort";
import { translationNames } from "@/lib/translations";
import { saveSort } from "@/lib/sortPreference";
import { hasInactiveDependencies, missingDependencies } from "@/lib/missing";
import type { ModListAction, ReadyState, SelectMode } from "@/state/modListReducer";

type WorkspaceProps = {
  gameId: string;
  state: ReadyState;
  dispatch: Dispatch<ModListAction>;
  missingOpen: boolean;
  onMissingOpenChange: (open: boolean) => void;
  onSort: () => void;
  /** Scans the game again after mods were removed (asking before discarding unsaved changes). */
  onModsRemoved: () => void;
  replacements: Replacements;
  userRules: UserRulesEditor;
};

/** Inactive and active lists, details of the selected mod and the issues panel. */
export function Workspace(props: WorkspaceProps) {
  const { gameId, state, dispatch, missingOpen, onMissingOpenChange, onSort, onModsRemoved } =
    props;
  const { replacements, userRules } = props;
  const issues = useIssues(gameId, state.active, userRules.revision);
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
  const activateDependencies = useActivateDependencies(gameId, state.active, dispatch, onSort);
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
  const deletion = useDeleteMods(gameId, onModsRemoved);
  const unsubscription = useUnsubscribeMods(gameId, onModsRemoved);
  useFolderStats(gameId, state.scan, dispatch);
  const openFolder = async (id: string) => {
    const result = await commands.openModFolder(gameId, id);
    if (result.status === "error") toast.error(describeError(result.error));
  };
  const openUrl = async (id: string) => {
    const result = await commands.openModUrl(gameId, id);
    if (result.status === "error") toast.error(describeError(result.error));
  };
  const shared = {
    mods: state.mods,
    issues: issuesById,
    stats: state.stats,
    selection,
    translations,
    onSelect: selectRow,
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
        <ModContextMenu
          state={state}
          dispatch={dispatch}
          onOpenFolder={(id) => void openFolder(id)}
          onOpenUrl={(id) => void openUrl(id)}
          onDelete={deletion.request}
          onUnsubscribe={unsubscription.request}
          onEditRules={userRules.show}
        >
          <ModDnd active={state.active} inactive={state.inactive} dispatch={dispatch}>
            <ModListPanel
              {...shared}
              title="Inactive"
              list="inactive"
              ids={state.inactive}
              toggle="activate"
              sort={state.inactiveSort}
              onSortChange={changeInactiveSort}
              onToggle={(id) => dispatch({ type: "activate", id })}
            />
            <ModListPanel
              {...shared}
              title="Active"
              list="active"
              ids={state.active}
              toggle="deactivate"
              onToggle={(id) => dispatch({ type: "deactivate", id })}
            />
          </ModDnd>
        </ModContextMenu>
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
        />
      </main>
      <IssuesPanel
        issues={issues}
        scanIssues={state.scan.report.issues}
        mods={state.mods}
        catalog={catalog}
        missingCount={state.missing.length + dependencies.length}
        ignoredCount={userRules.ignored.length}
        onSelect={select}
        onIgnore={(issue, scope) => void userRules.ignore(ignoreEntry(issue, scope))}
        onShowIgnored={() => userRules.show()}
        canActivateDependencies={hasInactiveDependencies(issues)}
        onShowMissing={() => onMissingOpenChange(true)}
        onActivateDependencies={() => void activateDependencies()}
      />
      <MissingModsDialog
        gameId={gameId}
        open={missingOpen}
        onOpenChange={onMissingOpenChange}
        missing={state.missing}
        dependencies={dependencies}
        catalog={catalog}
        onOpenWorkshop={(id) => void openWorkshop(id)}
        dispatch={dispatch}
      />
      <DeleteModsDialog deletion={deletion} mods={state.mods} />
      <UnsubscribeModsDialog unsubscription={unsubscription} mods={state.mods} />
    </>
  );
}
