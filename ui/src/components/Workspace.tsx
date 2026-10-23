import { useMemo, type Dispatch } from "react";

import { IssuesPanel } from "@/components/issues/IssuesPanel";
import { ModDetails } from "@/components/mods/ModDetails";
import { ModListPanel } from "@/components/mods/ModListPanel";
import { useIssues } from "@/hooks/useIssues";
import { groupIssues } from "@/lib/messages";
import type { ModListAction, ReadyState } from "@/state/modListReducer";

type WorkspaceProps = { gameId: string; state: ReadyState; dispatch: Dispatch<ModListAction> };

/** Inactive and active lists, details of the selected mod and the issues panel. */
export function Workspace({ gameId, state, dispatch }: WorkspaceProps) {
  const issues = useIssues(gameId, state.active);
  const issuesById = useMemo(() => groupIssues(issues), [issues]);
  const select = (id: string) => dispatch({ type: "select", id });
  const shared = {
    mods: state.mods,
    issues: issuesById,
    selected: state.selected,
    onSelect: select,
  };

  return (
    <>
      <main className="flex min-h-0 flex-1">
        <ModListPanel
          {...shared}
          title="Inactive"
          ids={state.inactive}
          toggle="activate"
          onToggle={(id) => dispatch({ type: "activate", id })}
        />
        <ModListPanel
          {...shared}
          title="Active"
          ids={state.active}
          toggle="deactivate"
          onToggle={(id) => dispatch({ type: "deactivate", id })}
          onReorder={(active) => dispatch({ type: "reorder", active })}
        />
        <ModDetails
          mod={state.selected ? state.mods[state.selected] : null}
          mods={state.mods}
          copies={state.selected ? state.copies[state.selected] : undefined}
          issues={state.selected ? issuesById[state.selected] : undefined}
        />
      </main>
      <IssuesPanel
        issues={issues}
        scanIssues={state.scan.report.issues}
        mods={state.mods}
        onSelect={select}
      />
    </>
  );
}
