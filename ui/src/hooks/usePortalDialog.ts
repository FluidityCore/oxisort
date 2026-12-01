import { useState } from "react";

import { commands, type InstallPlan_Serialize, type PortalModDetails_Serialize } from "@/bindings";
import type { PortalInstallState } from "@/components/portal/PortalInstallPanel";
import { outcomeOf, useLoaded, type Outcome } from "@/hooks/useLoaded";
import { usePortalInstall } from "@/hooks/usePortalInstall";
import { usePortalSearch } from "@/hooks/usePortalSearch";
import { usePortalUpdates } from "@/hooks/usePortalUpdates";
import { useZipDrop } from "@/hooks/useZipDrop";

/** What the portal dialog is showing: the search, or the installed mods' updates. */
export type PortalTab = "search" | "updates";

/** Everything the portal dialog shows: the search, the selected mod and how to install it. */
export function usePortalDialog(gameId: string, onInstalled: () => void, first: PortalTab) {
  const [tab, setTab] = useState<PortalTab>(first);
  const [selected, setSelected] = useState<string | null>(null);
  // Changes after an install, so the badges, the plan and the session are read again.
  const [version, setVersion] = useState(0);
  const search = usePortalSearch(gameId, version);
  const actions = usePortalInstall(gameId, () => {
    setVersion((now) => now + 1);
    onInstalled();
  });
  const details = useLoaded<PortalModDetails_Serialize>(`${selected}\u0000${version}`, async () =>
    selected ? outcomeOf(await commands.portalMod(gameId, selected)) : { ok: false, message: "" },
  );
  const session = useLoaded<boolean>(`session\u0000${version}`, async () =>
    outcomeOf(await commands.portalSession(gameId)),
  );
  const hasSession = session.outcome?.ok ? session.outcome.data : null;
  const updates = usePortalUpdates(gameId, version, { actions, session: hasSession });
  const expected = zipsNeeded(tab, details.outcome, updates.plan.outcome);
  const hovering = useZipDrop(true, (paths) => void actions.drop(paths, expected));
  const install: PortalInstallState = { actions, session: hasSession, hovering };
  const select = (name: string) => {
    setSelected(name);
    actions.clearDropped();
  };
  const show = (next: PortalTab) => {
    setTab(next);
    actions.clearDropped();
  };
  return { tab, show, search, selected, select, details, install, updates };
}

/** The zip names the tab on show is waiting for, to tell what a drop leaves missing. */
function zipsNeeded(
  tab: PortalTab,
  details: Outcome<PortalModDetails_Serialize> | null,
  updates: Outcome<InstallPlan_Serialize> | null,
): string[] {
  const plan =
    tab === "search" ? (details?.ok ? details.data.plan : null) : updates?.ok ? updates.data : null;
  return plan?.mods.map((mod) => mod.file_name) ?? [];
}
