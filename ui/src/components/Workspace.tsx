import { useMemo, type Dispatch } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { IssuesPanel } from "@/components/issues/IssuesPanel";
import { ModDetails } from "@/components/mods/ModDetails";
import { ModDnd } from "@/components/mods/ModDnd";
import { ModListPanel } from "@/components/mods/ModListPanel";
import { useIssues } from "@/hooks/useIssues";
import { rulesForMod } from "@/lib/communityRules";
import { describeError, groupIssues } from "@/lib/messages";
import type { ModListAction, ReadyState } from "@/state/modListReducer";

type WorkspaceProps = { gameId: string; state: ReadyState; dispatch: Dispatch<ModListAction> };

/** Inactive and active lists, details of the selected mod and the issues panel. */
export function Workspace({ gameId, state, dispatch }: WorkspaceProps) {
  const issues = useIssues(gameId, state.active);
  const issuesById = useMemo(() => groupIssues(issues), [issues]);
  const select = (id: string) => dispatch({ type: "select", id });
  const openFolder = async (id: string) => {
    const result = await commands.openModFolder(gameId, id);
    if (result.status === "error") toast.error(describeError(result.error));
  };
  const shared = {
    mods: state.mods,
    issues: issuesById,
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
          mod={state.selected ? state.mods[state.selected] : null}
          mods={state.mods}
          copies={state.selected ? state.copies[state.selected] : undefined}
          issues={state.selected ? issuesById[state.selected] : undefined}
          community={
            state.selected ? rulesForMod(state.scan.community_rules, state.selected) : null
          }
          onOpenFolder={(id) => void openFolder(id)}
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
