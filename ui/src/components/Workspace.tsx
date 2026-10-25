import { useMemo, type Dispatch } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { IssuesPanel } from "@/components/issues/IssuesPanel";
import { MissingModsDialog } from "@/components/issues/MissingModsDialog";
import { ModDetails } from "@/components/mods/ModDetails";
import { ModDnd } from "@/components/mods/ModDnd";
import { ModListPanel } from "@/components/mods/ModListPanel";
import { useActivateDependencies } from "@/hooks/useActivateDependencies";
import { useFolderStats } from "@/hooks/useFolderStats";
import { useIssues } from "@/hooks/useIssues";
import { rulesForMod } from "@/lib/communityRules";
import { describeError, groupIssues } from "@/lib/messages";
import type { InactiveSort } from "@/lib/modSort";
import { saveSort } from "@/lib/sortPreference";
import { hasInactiveDependencies, missingDependencies } from "@/lib/missing";
import type { ModListAction, ReadyState } from "@/state/modListReducer";

type WorkspaceProps = {
  gameId: string;
  state: ReadyState;
  dispatch: Dispatch<ModListAction>;
  missingOpen: boolean;
  onMissingOpenChange: (open: boolean) => void;
  onSort: () => void;
};

/** Inactive and active lists, details of the selected mod and the issues panel. */
export function Workspace(props: WorkspaceProps) {
  const { gameId, state, dispatch, missingOpen, onMissingOpenChange, onSort } = props;
  const issues = useIssues(gameId, state.active);
  const issuesById = useMemo(() => groupIssues(issues), [issues]);
  const dependencies = useMemo(
    () => missingDependencies(issues, state.mods, state.missing),
    [issues, state.mods, state.missing],
  );
  const activateDependencies = useActivateDependencies(gameId, state.active, dispatch, onSort);
  const changeInactiveSort = (sort: InactiveSort) => {
    saveSort(sort);
    dispatch({ type: "sortInactive", sort });
  };
  const select = (id: string) => dispatch({ type: "select", id });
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
    selected: state.selected,
    onSelect: select,
  };

  return (
    <>
      <main className="flex min-h-0 flex-1">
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
        />
      </main>
      <IssuesPanel
        issues={issues}
        scanIssues={state.scan.report.issues}
        mods={state.mods}
        missingCount={state.missing.length + dependencies.length}
        onSelect={select}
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
        dispatch={dispatch}
      />
    </>
  );
}
