import { useState } from "react";

import { commands, type InstallPlan_Serialize, type PortalUpdate } from "@/bindings";
import type { PortalInstallState } from "@/components/portal/PortalInstallPanel";
import { outcomeOf, useLoaded } from "@/hooks/useLoaded";

export type PortalUpdates = ReturnType<typeof usePortalUpdates>;

/**
 * The installed mods the portal has newer versions of, and how to update them: one click with the
 * game's session, else the plan's zips to bring (`target` holds the names being updated that way).
 */
export function usePortalUpdates(
  gameId: string,
  version: number,
  install: Pick<PortalInstallState, "actions" | "session">,
) {
  const [target, setTarget] = useState<string[] | null>(null);
  const [checked, setChecked] = useState(0);
  const [updated, setUpdated] = useState<string[]>([]);
  const list = useLoaded<PortalUpdate[]>(`updates\u0000${version}\u0000${checked}`, async () =>
    outcomeOf(await commands.portalCheckUpdates(gameId)),
  );
  const plan = useLoaded<InstallPlan_Serialize>(
    `plan\u0000${target?.join("\u0001")}\u0000${version}`,
    async () =>
      target
        ? outcomeOf(await commands.portalUpdatePlan(gameId, target))
        : { ok: false, message: "" },
  );
  const { actions } = install;
  // The scan that follows an install may not be done when the list is asked again, so what was
  // installed here is hidden whatever the portal list says.
  const gone = new Set([...updated, ...(actions.dropped?.installed ?? []).map((mod) => mod.name)]);

  const run = async (names: string[]) => {
    if (install.session === true && !actions.expired) {
      const end = await actions.update(names);
      setUpdated((now) => [...now, ...end.installed.map((mod) => mod.name)]);
      if (end.kind !== "needsSession") {
        setTarget(null);
        return;
      }
    }
    setTarget(names);
  };

  return {
    list,
    plan,
    target,
    gone,
    run,
    recheck: () => setChecked((count) => count + 1),
  };
}
