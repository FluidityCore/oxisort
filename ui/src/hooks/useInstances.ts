import { useEffect, useState } from "react";
import { t } from "i18next";
import { toast } from "sonner";

import { commands, type Instance, type Seed } from "@/bindings";
import { gameOf } from "@/lib/games";
import { describeError } from "@/lib/messages";
import type { CommandError } from "@/lib/types";

type Outcome<T> = { status: "ok"; data: T } | { status: "error"; error: CommandError };

/** The instances of the game `gameId` belongs to, and the actions on the one `gameId` names. */
export function useInstances(gameId: string, onSwitch: (key: string) => void) {
  const [instances, setInstances] = useState<Instance[]>([]);
  const [error, setError] = useState<string | null>(null);

  const [version, setVersion] = useState(0);

  useEffect(() => {
    void commands.listInstances(gameId).then((result) => {
      if (result.status === "ok") setInstances(result.data);
    });
  }, [gameId, version]);

  /** Runs `work`; reports its failure with `fail` and returns whether it worked. */
  const attempt = async <T>(
    work: () => Promise<Outcome<T>>,
    done: (data: T) => void,
    fail: (message: string) => void = setError,
  ) => {
    setError(null);
    const result = await work();
    if (result.status === "error") {
      fail(describeError(result.error));
      return false;
    }
    done(result.data);
    return true;
  };

  const create = (name: string, seed: Seed) =>
    attempt(
      () => commands.createInstance(gameId, name, seed),
      (made) => {
        toast.success(t("instances.created", { name: made.name }));
        onSwitch(made.key);
      },
    );

  const rename = (name: string) =>
    attempt(
      () => commands.renameInstance(gameId, name),
      () => setVersion((current) => current + 1),
    );

  const remove = () =>
    attempt(
      () => commands.deleteInstance(gameId),
      () => onSwitch(gameOf(gameId)),
    );

  const backup = () =>
    attempt(
      () => commands.backupInstance(gameId),
      (path) => path && toast.success(t("instances.backedUp", { path })),
      toast.error,
    );

  const restore = () =>
    attempt(
      () => commands.restoreInstance(gameId),
      (made) => {
        if (!made) return;
        toast.success(t("instances.restored", { name: made.name }));
        onSwitch(made.key);
      },
      toast.error,
    );

  const current = instances.find((instance) => instance.key === gameId);
  const clearError = () => setError(null);
  return {
    instances,
    current,
    error,
    clearError,
    actions: { create, rename, remove, backup, restore },
  };
}

export type InstancesApi = ReturnType<typeof useInstances>;
