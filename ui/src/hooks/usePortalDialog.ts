import { useState } from "react";

import { commands, type PortalModDetails_Serialize } from "@/bindings";
import type { PortalInstallState } from "@/components/portal/PortalInstallPanel";
import { outcomeOf, useLoaded } from "@/hooks/useLoaded";
import { usePortalInstall } from "@/hooks/usePortalInstall";
import { usePortalSearch } from "@/hooks/usePortalSearch";
import { useZipDrop } from "@/hooks/useZipDrop";

/** Everything the portal dialog shows: the search, the selected mod and how to install it. */
export function usePortalDialog(gameId: string, onInstalled: () => void) {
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
  const planned = details.outcome?.ok ? details.outcome.data.plan.mods : [];
  const expected = planned.map((mod) => mod.file_name);
  const hovering = useZipDrop(true, (paths) => void actions.drop(paths, expected));
  const install: PortalInstallState = {
    actions,
    session: session.outcome?.ok ? session.outcome.data : null,
    hovering,
  };
  const select = (name: string) => {
    setSelected(name);
    actions.clearDropped();
  };
  return { search, selected, select, details, install };
}
