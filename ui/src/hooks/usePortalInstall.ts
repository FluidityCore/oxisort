import { t } from "i18next";
import { useState } from "react";
import { toast } from "sonner";

import {
  commands,
  type CommandError,
  type InstalledMod,
  type PortalInstall_Serialize,
} from "@/bindings";
import { describeError } from "@/lib/messages";
import {
  fileLabel,
  installedNames,
  installOutcome,
  summarizeDrop,
  type DropSummary,
} from "@/lib/portal";

/** Tells the user what a drop installed and what it couldn't. */
export function announceDrop(summary: DropSummary): void {
  if (summary.installed.length > 0) {
    toast.success(t("portal.drop.installed", { names: installedNames(summary.installed) }));
  }
  if (summary.failed.length > 0) {
    const files = summary.failed.map((file) => fileLabel(file.path)).join(", ");
    toast.error(t("portal.drop.notInstalled", { files }));
  }
}

/** Installs the zips at `paths`; `expected` are the file names a plan still needs. */
export async function installZips(
  gameId: string,
  paths: string[],
  expected: string[],
): Promise<DropSummary | null> {
  const result = await commands.installDroppedMods(gameId, paths, expected);
  if (result.status === "error") {
    toast.error(describeError(result.error));
    return null;
  }
  const summary = summarizeDrop(result.data);
  announceDrop(summary);
  return summary;
}

/** How a one-click install or update ended, and what it put in `mods` before that. */
export type InstallEnd = {
  kind: "done" | "needsSession" | "failed";
  installed: InstalledMod[];
};

type InstallCall = Promise<
  { status: "ok"; data: PortalInstall_Serialize } | { status: "error"; error: CommandError }
>;

/** The ways of installing from the portal: one click with the game's session, or dropped zips. */
export function usePortalInstall(gameId: string, onInstalled: () => void) {
  const [busy, setBusy] = useState(false);
  const [dropped, setDropped] = useState<DropSummary | null>(null);
  const [expired, setExpired] = useState(false);

  const drop = async (paths: string[], expected: string[]) => {
    setBusy(true);
    try {
      const summary = await installZips(gameId, paths, expected);
      if (!summary) return;
      setDropped(summary);
      if (summary.installed.length > 0) onInstalled();
    } finally {
      setBusy(false);
    }
  };

  const choose = async (expected: string[]) => {
    const result = await commands.pickModZips();
    if (result.status === "error") toast.error(describeError(result.error));
    else if (result.data.length > 0) await drop(result.data, expected);
  };

  const run = async (call: () => InstallCall): Promise<InstallEnd> => {
    setBusy(true);
    try {
      const result = await call();
      if (result.status === "error") {
        toast.error(describeError(result.error));
        return { kind: "failed", installed: [] };
      }
      const outcome = installOutcome(result.data);
      if (outcome.installed.length > 0) {
        toast.success(t("portal.installed", { names: installedNames(outcome.installed) }));
        onInstalled();
      }
      if (outcome.kind === "needsSession") {
        setExpired(true);
        toast.warning(t("portal.sessionExpired"));
      }
      return {
        kind: outcome.kind === "done" ? "done" : "needsSession",
        installed: outcome.installed,
      };
    } finally {
      setBusy(false);
    }
  };

  const install = (name: string) => run(() => commands.portalInstall(gameId, name));
  const update = (names: string[]) => run(() => commands.portalUpdate(gameId, names));

  return {
    busy,
    dropped,
    expired,
    drop,
    choose,
    install,
    update,
    clearDropped: () => setDropped(null),
  };
}

/** Rescans after the zips dropped on the main window are installed. */
export async function installDroppedOnWindow(
  gameId: string,
  paths: string[],
  onInstalled: () => void,
): Promise<void> {
  const summary = await installZips(gameId, paths, []);
  if (summary && summary.installed.length > 0) onInstalled();
}
